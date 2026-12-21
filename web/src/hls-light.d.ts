// hls.js ships no types for its light build: it is the full build without subtitles, alternate audio, and DRM,
// with the same API.
declare module "hls.js/light" {
  export * from "hls.js";
  export { default } from "hls.js";
}
