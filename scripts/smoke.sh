#!/usr/bin/env bash
# The image's smoke test, as CI runs it after the build, in under three minutes: go2rtc with a test camera (FFmpeg's
# test picture and a tone, like a camera's PCMA), an S3-compatible bucket, and Sentinela. It checks that /health
# answers, that arming records a first segment into the bucket, that a SIGTERM stops it within 10 s, and that the
# database of the last release opens with this build.
#
#   scripts/smoke.sh sentinela:ci
set -euo pipefail

image="${1:?usage: scripts/smoke.sh <image>}"
go2rtc_image=alexxit/go2rtc:1.11.0
s3_image=rustfs/rustfs:1.1.0
work="$(mktemp -d)"
net=sentinela-smoke
key=smoke-only
secret=smoke-only-secret

cleanup() {
  docker rm -f smoke-sentinela smoke-previous smoke-go2rtc smoke-s3 >/dev/null 2>&1 || true
  docker volume rm smoke-data >/dev/null 2>&1 || true
  docker network rm "$net" >/dev/null 2>&1 || true
  rm -rf "$work"
}
trap cleanup EXIT
fail() {
  echo "smoke: $*" >&2
  docker logs smoke-sentinela 2>&1 | tail -50 >&2 || true
  exit 1
}

cat > "$work/go2rtc.yaml" <<'EOF'
api:
  listen: ":1984"
rtsp:
  listen: ":8554"
webrtc:
  listen: ""
streams:
  test: exec:ffmpeg -hide_banner -loglevel error -re -f lavfi -i testsrc=size=640x360:rate=15 -f lavfi -i sine=frequency=440:sample_rate=8000 -c:v libx264 -preset ultrafast -tune zerolatency -g 30 -pix_fmt yuv420p -c:a pcm_alaw -ar 8000 -ac 1 -f rtsp {output}
  test-sub: exec:ffmpeg -hide_banner -loglevel error -re -f lavfi -i testsrc=size=320x180:rate=15 -f lavfi -i sine=frequency=880:sample_rate=8000 -c:v libx264 -preset ultrafast -tune zerolatency -g 30 -pix_fmt yuv420p -c:a pcm_alaw -ar 8000 -ac 1 -f rtsp {output}
EOF
cat > "$work/sentinela.toml" <<'EOF'
[storage]
endpoint = "http://smoke-s3:9000"
bucket = "recordings"
region = "us-east-1"

[arming]
exit_delay_seconds = 0

[go2rtc]
url = "http://smoke-go2rtc:1984"

[[cameras]]
name = "test"
profile = "generic"
url = "rtsp://smoke-go2rtc:8554/test"
sub_url = "rtsp://smoke-go2rtc:8554/test-sub"
EOF
chmod 644 "$work"/*

docker network create "$net" >/dev/null
docker volume create smoke-data >/dev/null
docker run -d --name smoke-go2rtc --network "$net" -v "$work/go2rtc.yaml:/config/go2rtc.yaml:ro" "$go2rtc_image" >/dev/null
docker run -d --name smoke-s3 --network "$net" -p 127.0.0.1:19900:9000 --tmpfs /data:uid=10001,gid=10001 --tmpfs /logs:uid=10001,gid=10001 \
  -e RUSTFS_ACCESS_KEY="$key" -e RUSTFS_SECRET_KEY="$secret" "$s3_image" >/dev/null

s3() { curl -fsS --aws-sigv4 "aws:amz:us-east-1:s3" --user "$key:$secret" "$@"; }
for _ in $(seq 30); do s3 -X PUT http://127.0.0.1:19900/recordings >/dev/null 2>&1 && break; sleep 1; done
s3 http://127.0.0.1:19900/recordings >/dev/null || fail "the bucket didn't come up"

healthy() {
  for _ in $(seq 30); do
    if docker exec "$1" curl -fsS localhost:8080/health 2>/dev/null | grep -q '"status":"ok"'; then return 0; fi
    sleep 1
  done
  return 1
}

# The last release first, on the same volume: this build must open its database.
previous="$(git tag --list 'v*' --sort=-v:refname | head -n 1)"
if [ -n "$previous" ] && docker pull --quiet "ghcr.io/mairwunnx/sentinela:${previous#v}" >/dev/null 2>&1; then
  docker run -d --name smoke-previous -v smoke-data:/data "ghcr.io/mairwunnx/sentinela:${previous#v}" >/dev/null
  healthy smoke-previous || fail "the last release, $previous, didn't start"
  docker stop -t 10 smoke-previous >/dev/null
  echo "smoke: the database of $previous is ready for this build"
else
  echo "smoke: no earlier release to open the database of yet"
fi

docker run -d --name smoke-sentinela --network "$net" -v smoke-data:/data -v "$work/sentinela.toml:/config/sentinela.toml:ro" \
  -e SENTINELA_CONFIG=/config/sentinela.toml -e AWS_ACCESS_KEY_ID="$key" -e AWS_SECRET_ACCESS_KEY="$secret" "$image" >/dev/null
healthy smoke-sentinela || fail "/health didn't answer"
echo "smoke: /health answers"

docker exec smoke-sentinela curl -fsS -X POST localhost:8080/local/arm >/dev/null || fail "can't arm"
found=""
for _ in $(seq 60); do
  if s3 "http://127.0.0.1:19900/recordings?list-type=2&prefix=test/main/" | grep -q '\.m4s</Key>'; then found=yes; break; fi
  sleep 1
done
[ -n "$found" ] || fail "no segment reached the bucket within 60 s of arming"
echo "smoke: the first segment is in the bucket"

started=$(date +%s)
docker stop -t 10 smoke-sentinela >/dev/null
took=$(( $(date +%s) - started ))
docker logs smoke-sentinela 2>&1 | grep -q "Sentinela stopped" || fail "SIGTERM didn't stop it cleanly"
[ "$took" -lt 10 ] || fail "the stop took $took s"
echo "smoke: SIGTERM stopped it in $took s"
