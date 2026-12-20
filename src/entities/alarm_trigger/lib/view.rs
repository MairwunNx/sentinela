use super::effective::Triggers;
use crate::shared::infra::events::EventKind;
use crate::shared::infra::notify::{Answer, Button, Part, Text};

/// The kinds a person may switch, in the order the bot shows them.
const SHOWN: [EventKind; 4] = [EventKind::Person, EventKind::Motion, EventKind::Sound, EventKind::Contact];

/// The triggers as a message with a switch for each: what the bot shows for `/triggers` and after a press.
pub fn view(triggers: &Triggers) -> Answer {
    let source = if triggers.saved {
        Text::new("chosen in the bot or the web app", "elegidos en el bot o la web", "выбраны в боте или в вебе")
    } else {
        Text::new("from the config", "de la configuración", "из конфига")
    };
    let text = Text::new(
        format!("What raises the alarm while guarded ({}). Press to switch.", source.en),
        format!("Qué dispara la alarma con la vigilancia activada ({}). Pulsa para cambiar.", source.es),
        format!("Что поднимает тревогу под охраной ({}). Нажмите, чтобы переключить.", source.ru),
    );
    let buttons = SHOWN
        .iter()
        .map(|kind| {
            let mark = if triggers.kinds.contains(kind) { "✅" } else { "⬜" };
            let name = name(*kind);
            let label = Text::new(format!("{mark} {}", name.en), format!("{mark} {}", name.es), format!("{mark} {}", name.ru));
            vec![Button::press(label, format!("trigger-{}", kind.as_str()))]
        })
        .collect();
    Answer::part(Part::text(text).with_buttons(buttons))
}

fn name(kind: EventKind) -> Text {
    match kind {
        EventKind::Person => Text::new("A person", "Una persona", "Человек"),
        EventKind::Motion => Text::new("Motion", "Movimiento", "Движение"),
        EventKind::Sound => Text::new("Sound", "Sonido", "Звук"),
        EventKind::Contact => Text::new("An entry sensor", "Un sensor de entrada", "Датчик входа"),
        EventKind::Offline | EventKind::Online => Text::same(kind.as_str()),
    }
}
