//! HDR output through wp_color_management_v1: every wallpaper surface is tagged as PQ-encoded
//! BT.2020 and drawn with 10-bit `xbgr2101010` shm buffers. The client converts every image
//! (SDR ones included, with SDR white at the PQ reference of 203 cd/m²) before sending it.

use common::log::{info, warn};
use waybackend::{Waybackend, objman::ObjectManager, types::ObjectId};

use crate::{
    WaylandObject,
    wayland::{
        wp_color_management_surface_v1, wp_color_manager_v1, wp_image_description_creator_params_v1,
        wp_image_description_v1,
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// HDR was not requested, or the compositor can't do it
    Off,
    /// Waiting for the compositor's capabilities or for the image description
    Pending,
    /// The image description every wallpaper surface uses
    Ready(ObjectId),
}

pub struct Hdr {
    pub manager: Option<ObjectId>,
    pub state: State,
    pq: bool,
    bt2020: bool,
    parametric: bool,
    perceptual: bool,
    shm_10bit: bool,
    desc: Option<ObjectId>,
}

impl Hdr {
    pub fn new(requested: bool, manager: Option<ObjectId>) -> Self {
        let state = match (requested, manager) {
            (false, _) => State::Off,
            (true, None) => {
                warn!("HDR requested, but the compositor has no wp_color_manager_v1. Using SDR.");
                State::Off
            }
            (true, Some(_)) => State::Pending,
        };
        Self {
            manager,
            state,
            pq: false,
            bt2020: false,
            parametric: false,
            perceptual: false,
            shm_10bit: false,
            desc: None,
        }
    }

    pub fn is_pending(&self) -> bool {
        self.state == State::Pending
    }

    pub fn set_shm_10bit(&mut self) {
        self.shm_10bit = true;
    }

    pub fn supported_feature(&mut self, feature: wp_color_manager_v1::Feature) {
        if feature == wp_color_manager_v1::Feature::parametric {
            self.parametric = true;
        }
    }

    pub fn supported_tf(&mut self, tf: wp_color_manager_v1::TransferFunction) {
        if tf == wp_color_manager_v1::TransferFunction::St2084Pq {
            self.pq = true;
        }
    }

    pub fn supported_primaries(&mut self, primaries: wp_color_manager_v1::Primaries) {
        if primaries == wp_color_manager_v1::Primaries::Bt2020 {
            self.bt2020 = true;
        }
    }

    pub fn supported_intent(&mut self, intent: wp_color_manager_v1::RenderIntent) {
        if intent == wp_color_manager_v1::RenderIntent::perceptual {
            self.perceptual = true;
        }
    }

    /// The compositor has listed its capabilities: ask for a PQ / BT.2020 image description
    pub fn manager_done(
        &mut self,
        backend: &mut Waybackend,
        objman: &mut ObjectManager<WaylandObject>,
    ) {
        if self.state != State::Pending || self.desc.is_some() {
            return;
        }
        let Some(manager) = self.manager else { return };
        if !(self.parametric && self.pq && self.bt2020 && self.perceptual) {
            warn!(
                "HDR requested, but the compositor lacks parametric PQ/BT.2020 image descriptions. \
                Using SDR."
            );
            self.state = State::Off;
            return;
        }

        let creator = objman.create(WaylandObject::ImageDescCreator);
        wp_color_manager_v1::req::create_parametric_creator(backend, manager, creator).unwrap();
        wp_image_description_creator_params_v1::req::set_tf_named(
            backend,
            creator,
            wp_color_manager_v1::TransferFunction::St2084Pq,
        )
        .unwrap();
        wp_image_description_creator_params_v1::req::set_primaries_named(
            backend,
            creator,
            wp_color_manager_v1::Primaries::Bt2020,
        )
        .unwrap();
        let desc = objman.create(WaylandObject::ImageDesc);
        wp_image_description_creator_params_v1::req::create(backend, creator, desc).unwrap();
        self.desc = Some(desc);
    }

    /// Returns true if HDR is now in use
    pub fn description_ready(&mut self, backend: &mut Waybackend, desc: ObjectId) -> bool {
        if self.desc != Some(desc) || self.state != State::Pending {
            return false;
        }
        // shm formats are announced when wl_shm is bound, which is long before this reply
        if !self.shm_10bit {
            warn!(
                "HDR requested, but the compositor doesn't accept 10-bit (xbgr2101010) shm buffers. \
                Using SDR."
            );
            wp_image_description_v1::req::destroy(backend, desc).unwrap();
            self.desc = None;
            self.state = State::Off;
            return false;
        }
        info!("HDR enabled: PQ / BT.2020, 10-bit buffers");
        self.state = State::Ready(desc);
        true
    }

    pub fn description_failed(&mut self, desc: ObjectId, msg: &str) {
        if self.desc != Some(desc) {
            return;
        }
        warn!("HDR requested, but the compositor rejected the PQ image description: {msg}");
        self.desc = None;
        self.state = State::Off;
    }

    /// Tags `surface` with the HDR image description. Returns the color management surface
    pub fn tag_surface(
        &self,
        backend: &mut Waybackend,
        objman: &mut ObjectManager<WaylandObject>,
        surface: ObjectId,
    ) -> Option<ObjectId> {
        let (State::Ready(desc), Some(manager)) = (self.state, self.manager) else {
            return None;
        };
        let color_surface = objman.create(WaylandObject::ColorSurface);
        wp_color_manager_v1::req::get_surface(backend, manager, color_surface, surface).unwrap();
        wp_color_management_surface_v1::req::set_image_description(
            backend,
            color_surface,
            desc,
            wp_color_manager_v1::RenderIntent::perceptual,
        )
        .unwrap();
        Some(color_surface)
    }
}
