use super::*;
use egui::{
    Key, Modifiers,
    accesskit::{Action, Node, Role, TreeUpdate},
};

struct BoardUi {
    app: App,
    ctx: egui::Context,
}

impl BoardUi {
    fn new() -> Self {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        // Keep the test independent of the player's autosave.
        let app = App::new(Game::default(), None, String::new(), Some(String::new()));
        let mut ui = Self { app, ctx };
        ui.frame(vec![]);
        ui
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> TreeUpdate {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 450.0),
            )),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| {
            eframe::App::ui(&mut self.app, ui, &mut eframe::Frame::_new_kittest());
        });
        output.textures_delta.clear();
        output.platform_output.accesskit_update.unwrap()
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) -> TreeUpdate {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        self.frame(vec![event(true)]);
        self.frame(vec![event(false)])
    }

    fn key(&mut self, key: Key) -> TreeUpdate {
        self.press(key, Modifiers::NONE)
    }

    fn back_tab(&mut self) -> TreeUpdate {
        self.press(Key::Tab, Modifiers::SHIFT)
    }

    fn enter_board(&mut self) {
        for _ in 0..4 {
            self.key(Key::Tab);
        }
        assert_eq!(focused(&self.key(Key::Tab)).label(), Some("Light theme"));
        assert_eq!(focused(&self.key(Key::Tab)).label(), Some("e2, White pawn"));
    }
}

fn focused(tree: &TreeUpdate) -> &Node {
    let (_, node) = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
    node
}

#[test]
fn board_is_one_tab_stop_in_both_directions_after_play() {
    let mut ui = BoardUi::new();
    ui.enter_board();
    let selected = ui.key(Key::Enter);
    assert_eq!(focused(&selected).label(), Some("e2, White pawn, selected"));
    assert_eq!(
        focused(&selected).toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    ui.key(Key::ArrowUp);
    assert_eq!(focused(&ui.back_tab()).label(), Some("Light theme"));
    assert_eq!(
        focused(&ui.key(Key::Tab)).label(),
        Some("e3, empty, legal destination")
    );
    assert_eq!(
        focused(&ui.key(Key::ArrowUp)).label(),
        Some("e4, empty, legal destination")
    );
    let played = ui.key(Key::Space);
    assert_eq!(focused(&played).label(), Some("e4, White pawn"));
    assert_eq!(ui.app.game.san_history(), &["e4"]);
    assert!(
        played
            .nodes
            .iter()
            .any(|(_, node)| node.role() == Role::Status
                && node.label() == Some("Black to move")
                && node.live() == Some(egui::accesskit::Live::Polite))
    );

    let sidebar = ui.key(Key::Tab);
    assert!(
        sidebar
            .nodes
            .iter()
            .any(|(id, node)| focused(&sidebar).labelled_by().contains(id)
                && node.value() == Some("Minutes"))
    );
    assert_eq!(ui.key(Key::ArrowUp).focus, sidebar.focus);
    assert_eq!(focused(&ui.back_tab()).label(), Some("e4, White pawn"));
    assert_eq!(focused(&ui.back_tab()).label(), Some("Light theme"));
    assert_eq!(focused(&ui.key(Key::Tab)).label(), Some("e4, White pawn"));
}

#[test]
fn new_game_resets_the_entry_square_without_taking_focus() {
    let mut ui = BoardUi::new();
    ui.enter_board();
    ui.key(Key::ArrowRight);
    ui.key(Key::Space);
    for _ in 0..5 {
        ui.back_tab();
    }
    assert_eq!(focused(&ui.key(Key::Enter)).label(), Some("New game"));
    assert!(ui.app.selected.is_none());
    for _ in 0..4 {
        ui.key(Key::Tab);
    }
    assert_eq!(focused(&ui.key(Key::Tab)).label(), Some("e2, White pawn"));
}

#[test]
fn flipped_board_keeps_focus_on_cancel_and_at_edges() {
    let mut ui = BoardUi::new();
    ui.enter_board();
    ui.back_tab();
    assert_eq!(focused(&ui.back_tab()).label(), Some("Flip board"));
    ui.key(Key::Enter);
    ui.key(Key::Tab);
    ui.key(Key::Tab);
    ui.key(Key::Space);
    assert_eq!(
        focused(&ui.key(Key::ArrowDown)).label(),
        Some("e3, empty, legal destination")
    );
    assert_eq!(focused(&ui.key(Key::Escape)).label(), Some("e3, empty"));
    assert_eq!(focused(&ui.key(Key::ArrowLeft)).label(), Some("f3, empty"));
    for _ in 0..5 {
        ui.key(Key::ArrowRight);
    }
    assert_eq!(focused(&ui.key(Key::ArrowRight)).label(), Some("a3, empty"));
    assert_eq!(focused(&ui.back_tab()).label(), Some("Light theme"));
}

#[test]
fn every_square_accepts_accesskit_focus_and_click() {
    let mut ui = BoardUi::new();
    let tree = ui.frame(vec![]);
    let request = |target_node, action| {
        egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node,
            data: None,
        })
    };
    for square in Square::ALL {
        let name = format!("{square}, ");
        let (id, node) = tree
            .nodes
            .iter()
            .find(|(_, node)| node.label().is_some_and(|label| label.starts_with(&name)))
            .unwrap();
        assert_eq!(node.role(), Role::Button);
        assert!(node.supports_action(Action::Focus));
        assert!(node.supports_action(Action::Click));
        assert_eq!(ui.frame(vec![request(*id, Action::Focus)]).focus, *id);
    }
    let target = tree
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("a2, White pawn"))
        .unwrap()
        .0;
    assert_eq!(ui.frame(vec![request(target, Action::Click)]).focus, target);
    assert_eq!(
        focused(&ui.key(Key::ArrowUp)).label(),
        Some("a3, empty, legal destination")
    );
}
