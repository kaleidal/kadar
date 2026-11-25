use wayland_client::backend::ObjectId;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};

use super::State;
use crate::settings::Game;

#[derive(Default)]
pub struct Details {
    title: String,
    app_id: String,
}

impl Details {
    fn shows(&self, game: &Game) -> bool {
        game.app_ids
            .iter()
            .any(|app_id| self.app_id.eq_ignore_ascii_case(app_id))
            || self.app_id.eq_ignore_ascii_case(&game.name)
            || self.title == game.name
    }
}

impl State {
    fn describe(&mut self, toplevel: &ObjectId) -> &mut Details {
        self.toplevels
            .get_mut(toplevel)
            .expect("toplevels are listed before they're described")
    }
}

impl Dispatch<ExtForeignToplevelListV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            state.toplevels.insert(toplevel.id(), Details::default());
        }
    }

    event_created_child!(State, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for State {
    fn event(
        state: &mut Self,
        toplevel: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        let id = toplevel.id();
        match event {
            ext_foreign_toplevel_handle_v1::Event::Title { title } => {
                state.describe(&id).title = title
            }
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                state.describe(&id).app_id = app_id;
            }
            ext_foreign_toplevel_handle_v1::Event::Done
                if state.recording.is_none() && state.toplevels[&id].shows(&state.game) =>
            {
                state.record(toplevel, queue);
            }
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                state.toplevels.remove(&id);
                toplevel.destroy();
            }
            _ => {}
        }
    }
}
