#![doc = include_str!("../README.md")]
use log::trace;
use ntz_parser::parse;
use ntz_protocol::{
    VirtualPathId,
    engine::{FileStack, StateWorkingSet, VirtualPath},
    report_parse_error,
};
use std::path::PathBuf;

fn create_virt_file(working_set: &mut StateWorkingSet, name: &str, content: &str) -> VirtualPathId {
    let sanitized_name = PathBuf::from(name).to_string_lossy().to_string();
    let file_id = working_set.add_file(&sanitized_name, content.as_bytes());

    working_set.add_virtual_path(sanitized_name, VirtualPath::File(file_id))
}

pub fn load_standard_library(
    engine_state: &mut ntz_protocol::engine::EngineState,
) -> Result<(), miette::ErrReport> {
    trace!("load_standard_library");

    let mut working_set = StateWorkingSet::new(engine_state);

    // Contents of the std virtual directory
    let mut std_virt_paths = vec![];

    // std/mod.ntz
    let std_mod_virt_file_id = create_virt_file(
        &mut working_set,
        "std/mod.ntz",
        include_str!("../std/mod.ntz"),
    );
    std_virt_paths.push(std_mod_virt_file_id);

    // Submodules/subdirectories ... std/<module>/mod.ntz
    let mut std_submodules = vec![
        // Loaded at startup - Not technically part of std
        (
            "mod.ntz",
            "std/prelude",
            include_str!("../std/prelude/mod.ntz"),
        ),
        // std submodules
        ("mod.ntz", "std/assert", include_str!("../std/assert/mod.ntz")),
        ("mod.ntz", "std/bench", include_str!("../std/bench/mod.ntz")),
        ("mod.ntz", "std/dirs", include_str!("../std/dirs/mod.ntz")),
        ("mod.ntz", "std/dt", include_str!("../std/dt/mod.ntz")),
        (
            "mod.ntz",
            "std/formats",
            include_str!("../std/formats/mod.ntz"),
        ),
        ("mod.ntz", "std/help", include_str!("../std/help/mod.ntz")),
        ("mod.ntz", "std/input", include_str!("../std/input/mod.ntz")),
        ("mod.ntz", "std/iter", include_str!("../std/iter/mod.ntz")),
        ("mod.ntz", "std/log", include_str!("../std/log/mod.ntz")),
        ("mod.ntz", "std/math", include_str!("../std/math/mod.ntz")),
        ("mod.ntz", "std/util", include_str!("../std/util/mod.ntz")),
        ("mod.ntz", "std/xml", include_str!("../std/xml/mod.ntz")),
        ("mod.ntz", "std/config", include_str!("../std/config/mod.ntz")),
        (
            "mod.ntz",
            "std/testing",
            include_str!("../std/testing/mod.ntz"),
        ),
        ("mod.ntz", "std/clip", include_str!("../std/clip/mod.ntz")),
        ("mod.ntz", "std/random", include_str!("../std/random/mod.ntz")),
    ];

    for (filename, std_subdir_name, content) in std_submodules.drain(..) {
        let mod_dir = PathBuf::from(std_subdir_name);
        let name = mod_dir.join(filename);
        let virt_file_id = create_virt_file(&mut working_set, &name.to_string_lossy(), content);

        // Place file in virtual subdir
        let mod_dir_filelist = vec![virt_file_id];

        let virt_dir_id = working_set.add_virtual_path(
            mod_dir.to_string_lossy().to_string(),
            VirtualPath::Dir(mod_dir_filelist),
        );
        // Add the subdir to the list of paths in std
        std_virt_paths.push(virt_dir_id);
    }

    // Create std virtual dir with all subdirs and files
    let std_dir = PathBuf::from("std").to_string_lossy().to_string();
    let _ = working_set.add_virtual_path(std_dir, VirtualPath::Dir(std_virt_paths));

    // Add std-rfc files
    let mut std_rfc_virt_paths = vec![];

    // std-rfc/mod.ntz
    let std_rfc_mod_virt_file_id = create_virt_file(
        &mut working_set,
        "std-rfc/mod.ntz",
        include_str!("../std-rfc/mod.ntz"),
    );
    std_rfc_virt_paths.push(std_rfc_mod_virt_file_id);

    // Submodules/subdirectories ... std-rfc/<module>/mod.ntz
    let mut std_rfc_submodules = vec![
        (
            "mod.ntz",
            "std-rfc/conversions",
            include_str!("../std-rfc/conversions/mod.ntz"),
        ),
        (
            "mod.ntz",
            "std-rfc/date",
            include_str!("../std-rfc/date/mod.ntz"),
        ),
        #[cfg(feature = "sqlite")]
        ("mod.ntz", "std-rfc/kv", include_str!("../std-rfc/kv/mod.ntz")),
        (
            "mod.ntz",
            "std-rfc/path",
            include_str!("../std-rfc/path/mod.ntz"),
        ),
        (
            "mod.ntz",
            "std-rfc/str",
            include_str!("../std-rfc/str/mod.ntz"),
        ),
        (
            "mod.ntz",
            "std-rfc/tables",
            include_str!("../std-rfc/tables/mod.ntz"),
        ),
        (
            "mod.ntz",
            "std-rfc/iter",
            include_str!("../std-rfc/iter/mod.ntz"),
        ),
        (
            "mod.ntz",
            "std-rfc/random",
            include_str!("../std-rfc/random/mod.ntz"),
        ),
        (
            "mod.ntz",
            "std-rfc/xml",
            include_str!("../std-rfc/xml/mod.ntz"),
        ),
        ("mod.ntz", "std-rfc/pb", include_str!("../std-rfc/pb/mod.ntz")),
        (
            "mod.ntz",
            "std-rfc/url",
            include_str!("../std-rfc/url/mod.ntz"),
        ),
    ];

    for (filename, std_rfc_subdir_name, content) in std_rfc_submodules.drain(..) {
        let mod_dir = PathBuf::from(std_rfc_subdir_name);
        let name = mod_dir.join(filename);
        let virt_file_id = create_virt_file(&mut working_set, &name.to_string_lossy(), content);

        // Place file in virtual subdir
        let mod_dir_filelist = vec![virt_file_id];

        let virt_dir_id = working_set.add_virtual_path(
            mod_dir.to_string_lossy().to_string(),
            VirtualPath::Dir(mod_dir_filelist),
        );
        // Add the subdir to the list of paths in std
        std_rfc_virt_paths.push(virt_dir_id);
    }

    // Create std virtual dir with all subdirs and files
    let std_rfc_dir = PathBuf::from("std-rfc").to_string_lossy().to_string();
    let _ = working_set.add_virtual_path(std_rfc_dir, VirtualPath::Dir(std_rfc_virt_paths));

    // Load prelude
    let (_, delta) = {
        let source = "
# Prelude
use std/prelude *
";

        // Add a placeholder file to the stack of files being evaluated.
        // The name of this file doesn't matter; it's only there to set the current working directory to NU_STDLIB_VIRTUAL_DIR.
        let placeholder = PathBuf::from("load std/prelude");
        working_set.files = FileStack::with_file(placeholder);

        let block = parse(
            &mut working_set,
            Some("loading stdlib prelude"),
            source.as_bytes(),
            false,
        );

        // Remove the placeholder file from the stack of files being evaluated.
        working_set.files.pop();

        if let Some(err) = working_set.parse_errors.first() {
            report_parse_error(None, &working_set, err);
        }

        (block, working_set.render())
    };

    engine_state.merge_delta(delta)?;

    Ok(())
}
