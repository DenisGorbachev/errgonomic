mod get_root_error;
mod partition_result;

pub use get_root_error::*;
pub use partition_result::*;

cfg_if::cfg_if! {
    if #[cfg(feature = "std")] {
        mod writeln_error;
        mod write_to_named_temp_file;
        mod errgonomic_temp_dir;
        mod exit;
        pub use writeln_error::*;
        pub use write_to_named_temp_file::*;
        pub use errgonomic_temp_dir::*;
        pub use exit::*;
    }
}

cfg_if::cfg_if! {
    if #[cfg(all(feature = "process"))] {
        mod render_command;
        pub use render_command::*;
    }
}
