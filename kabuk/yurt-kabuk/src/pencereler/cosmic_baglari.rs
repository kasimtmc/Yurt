//! COSMIC pencere protokollerinin `wayland-scanner` ile üretilen istemci bağları.
//!
//! Üç parça: `zcosmic_toplevel_info_v1` (+ `zcosmic_toplevel_handle_v1`) ve
//! `zcosmic_toplevel_manager_v1`. `ext_foreign_toplevel_*` türleri
//! `wayland_protocols::ext::foreign_toplevel_list::v1::client` içindedir.
//! Kaynak ve sürüm bilgisi: `protokoller/KAYNAK.md`.

#![allow(
    missing_docs,
    clippy::all,
    non_camel_case_types,
    unused_imports,
    unused_variables
)]

/// Yer tutucu: yalnızca `zcosmic_workspace_handle_v1` adını çözer.
mod calisma_alani_yer_tutucu {
    pub mod client {
        use wayland_client::protocol::*;
        use wayland_client::{self, Connection, Dispatch, Proxy, QueueHandle};

        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("protokoller/cosmic-workspace-yer-tutucu.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_client_code!("protokoller/cosmic-workspace-yer-tutucu.xml");
    }
}

/// `zcosmic_toplevel_info_v1` ve `zcosmic_toplevel_handle_v1`.
pub mod toplevel_info {
    pub mod client {
        use super::super::calisma_alani_yer_tutucu::client::__interfaces::*;
        use super::super::calisma_alani_yer_tutucu::client::*;
        use wayland_client::protocol::*;
        use wayland_client::{self, Connection, Dispatch, Proxy, QueueHandle};
        use wayland_protocols::ext::foreign_toplevel_list::v1::client::*;
        use wayland_protocols::ext::workspace::v1::client::*;

        pub mod __interfaces {
            use super::super::super::calisma_alani_yer_tutucu::client::__interfaces::*;
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            use wayland_protocols::ext::foreign_toplevel_list::v1::client::__interfaces::*;
            use wayland_protocols::ext::workspace::v1::client::__interfaces::*;
            wayland_scanner::generate_interfaces!(
                "protokoller/cosmic-toplevel-info-unstable-v1.xml"
            );
        }
        use self::__interfaces::*;

        wayland_scanner::generate_client_code!("protokoller/cosmic-toplevel-info-unstable-v1.xml");
    }
}

/// `zcosmic_toplevel_manager_v1`.
pub mod toplevel_management {
    pub mod client {
        use super::super::calisma_alani_yer_tutucu::client::*;
        use super::super::toplevel_info::client::*;
        use wayland_client::protocol::*;
        use wayland_client::{self, Connection, Dispatch, Proxy, QueueHandle};
        use wayland_protocols::ext::workspace::v1::client::*;

        pub mod __interfaces {
            use super::super::super::calisma_alani_yer_tutucu::client::__interfaces::*;
            use super::super::super::toplevel_info::client::__interfaces::*;
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            use wayland_protocols::ext::workspace::v1::client::__interfaces::*;
            wayland_scanner::generate_interfaces!(
                "protokoller/cosmic-toplevel-management-unstable-v1.xml"
            );
        }
        use self::__interfaces::*;

        wayland_scanner::generate_client_code!(
            "protokoller/cosmic-toplevel-management-unstable-v1.xml"
        );
    }
}

pub use toplevel_info::client::{zcosmic_toplevel_handle_v1, zcosmic_toplevel_info_v1};
pub use toplevel_management::client::zcosmic_toplevel_manager_v1;
