use std::collections::HashMap;

use anyhow::Result;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    backend::ObjectId,
    event_created_child,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry::WlRegistry,
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};

use super::access;
use crate::OpenWindow;

#[derive(Default)]
struct Listing {
    order: Vec<ObjectId>,
    windows: HashMap<ObjectId, OpenWindow>,
}

pub async fn list() -> Result<Vec<OpenWindow>> {
    let Some(connection) = access::connect().await? else {
        return Ok(Vec::new());
    };
    let (globals, mut queue) = registry_queue_init::<Listing>(&connection)?;
    globals.bind::<ExtForeignToplevelListV1, _, _>(&queue.handle(), 1..=1, ())?;
    let mut listing = Listing::default();
    queue.roundtrip(&mut listing)?;
    queue.roundtrip(&mut listing)?;
    let Listing { order, mut windows } = listing;
    Ok(order.iter().filter_map(|id| windows.remove(id)).collect())
}

impl Dispatch<ExtForeignToplevelListV1, ()> for Listing {
    fn event(
        listing: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            listing.order.push(toplevel.id());
            listing.windows.insert(toplevel.id(), OpenWindow::default());
        }
    }

    event_created_child!(Listing, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for Listing {
    fn event(
        listing: &mut Self,
        toplevel: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(window) = listing.windows.get_mut(&toplevel.id()) else {
            return;
        };
        match event {
            ext_foreign_toplevel_handle_v1::Event::Title { title } => window.title = title,
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => window.app_id = app_id,
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                listing.windows.remove(&toplevel.id());
            }
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Listing {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
