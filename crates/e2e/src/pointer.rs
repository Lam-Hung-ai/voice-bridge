//! Chuột ảo, để bấm vào khung nổi như người dùng thật.

use crate::{Res, pause};
use std::os::unix::net::UnixStream;
use std::path::Path;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_pointer::ButtonState;
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1;

const LEFT_BUTTON: u32 = 0x110;

pub struct Pointer {
    events: EventQueue<Ignored>,
    pointer: ZwlrVirtualPointerV1,
}

impl Pointer {
    pub fn connect(socket: &Path) -> Res<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket)?)?;
        let (globals, events) = registry_queue_init::<Ignored>(&connection)?;
        let queue = events.handle();
        let manager: ZwlrVirtualPointerManagerV1 = globals.bind(&queue, 1..=2, ())?;
        let pointer = manager.create_virtual_pointer(None, &queue, ());
        Ok(Self { events, pointer })
    }

    pub fn click(mut self) -> Res {
        // Nhích một chút: có ứng dụng chỉ nhận cú bấm sau khi thấy chuột di chuyển.
        self.pointer.motion(0, 1.0, 0.0);
        self.pointer.frame();
        for (ms, state) in [(20, ButtonState::Pressed), (60, ButtonState::Released)] {
            self.events.roundtrip(&mut Ignored)?;
            pause(40);
            self.pointer.button(ms, LEFT_BUTTON, state);
            self.pointer.frame();
        }
        self.events.roundtrip(&mut Ignored)?;
        self.pointer.destroy();
        self.events.roundtrip(&mut Ignored)?;
        Ok(())
    }
}

struct Ignored;

delegate_noop!(Ignored: ignore ZwlrVirtualPointerManagerV1);
delegate_noop!(Ignored: ignore ZwlrVirtualPointerV1);

impl Dispatch<WlRegistry, GlobalListContents> for Ignored {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
