use core::str;
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    chips: Vec<String>,
}

fn main() {
    env_logger::init();
    let args = Cli::parse();

    if !std::env::var("IDF_PATH").is_ok() {
        eprintln!("No activated ESP-IDF installation");
        std::process::exit(-2);
    }

    if !Path::new("version").exists() {
        eprintln!("Execute in the root of the project");
        std::process::exit(-1);
    }

    let chips = if args.chips.is_empty() {
        let mut chips: Vec<String> = fs::read_dir("./libs")
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().into_string().unwrap())
            .collect();
        chips.sort();
        chips
    } else {
        args.chips
    };

    let previous_version = fs::read_to_string("version").unwrap();
    let mut bt_sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for chip in chips {
        for source in process(&chip) {
            bt_sources.entry(source).or_default().push(chip.clone());
        }
    }

    // copy chip independent headers
    let idf_path = std::env::var("IDF_PATH").unwrap();
    let dst = "./include";

    log::info!("Copy common headers");
    // Headers ESP-IDF dropped would otherwise linger, so only keep the chip directories.
    for entry in fs::read_dir(dst).unwrap().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_dir() && Path::new("./libs").join(entry.file_name()).is_dir() {
            continue;
        }
        if path.is_dir() {
            fs::remove_dir_all(&path).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
    }
    copy_files(
        &format!("{idf_path}/components/wpa_supplicant/esp_supplicant/include"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_phy/include"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_phy/include/esp_private"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_coex/include"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_wifi/include"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_wifi/include/esp_private"),
        &format!("{dst}/esp_private"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_wifi/include/local"),
        &format!("{dst}/local"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_coex/include/private"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_timer/include"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_system/include"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/esp_event/include"),
        &format!("{dst}"),
    );
    copy_files(
        &format!("{idf_path}/components/nvs_flash/include"),
        &format!("{dst}"),
    );
    copy_file(
        &format!("{idf_path}/components/esp_common/include/esp_err.h"),
        &format!("{dst}/esp_err.h"),
    );
    copy_file(
        &format!("{idf_path}/components/esp_common/include/esp_compiler.h"),
        &format!("{dst}/esp_compiler.h"),
    );
    // ESP-IDF 6.0 removed esp_interface.h; wifi_interface_t is in
    // esp_wifi_types_generic.h (copied with the wifi include tree above).
    copy_file(
        &format!("{idf_path}/components/esp_hw_support/include/esp_private/esp_pmu.h"),
        &format!("{dst}/esp_private/esp_pmu.h"),
    );
    copy_file(
        &format!("{idf_path}/components/esp_hw_support/include/esp_private/esp_modem_clock.h"),
        &format!("{dst}/esp_private/esp_modem_clock.h"),
    );
    copy_file(
        &format!("{idf_path}/components/hal/include/hal/modem_clock_types.h"),
        &format!("{dst}/hal/modem_clock_types.h"),
    );

    copy_file(
        &format!("{idf_path}/components/esp_common/include/esp_bit_defs.h"),
        &format!("{dst}/esp_bit_defs.h"),
    );
    copy_file(
        &format!("{idf_path}/components/esp_common/include/esp_attr.h"),
        &format!("{dst}/esp_attr.h"),
    );
    copy_file(
        &format!("{idf_path}/components/esp_common/include/esp_types.h"),
        &format!("{dst}/esp_types.h"),
    );
    copy_file(
        &format!("{idf_path}/components/esp_common/include/esp_assert.h"),
        &format!("{dst}/esp_assert.h"),
    );
    copy_file(
        &format!("{idf_path}/components/esp_hw_support/etm/include/esp_etm.h"),
        &format!("{dst}/esp_etm.h"),
    );
    copy_file(
        &format!("{idf_path}/components/hal/include/hal/etm_types.h"),
        &format!("{dst}/hal/etm_types.h"),
    );
    copy_file(
        &format!("{idf_path}/components/bt/host/nimble/nimble/nimble/include/nimble/nimble_npl.h"),
        &format!("{dst}/nimble/nimble_npl.h"),
    );
    copy_file(
        &format!(
            "{idf_path}/components/bt/host/nimble/nimble/porting/npl/dummy/include/nimble/nimble_npl_os.h"
        ),
        &format!("{dst}/nimble/nimble_npl_os.h"),
    );

    copy_file(
        &format!("{idf_path}/components/esp_hal_pmu/include/hal/pmu_types.h"),
        &format!("{dst}/hal/pmu_types.h"),
    );
    copy_file(
        &format!("{idf_path}/components/hal/platform_port/include/hal/assert.h"),
        &format!("{dst}/hal/assert.h"),
    );
    copy_file(
        &format!("{idf_path}/components/hal/platform_port/include/hal/misc.h"),
        &format!("{dst}/hal/misc.h"),
    );
    copy_file(
        &format!("{idf_path}/components/hal/include/hal/modem_clock_hal.h"),
        &format!("{dst}/hal/modem_clock_hal.h"),
    );

    replace_in_file(
        &format!("{dst}/hal/modem_clock_hal.h"),
        r#"#include "hal/regi2c_ctrl_ll.h""#,
        "",
    );
    replace_in_file(
        &format!("{dst}/esp_private/esp_modem_clock.h"),
        r#"#include "hal/regi2c_ctrl_ll.h""#,
        "",
    );

    replace_in_file(&format!("{dst}/esp_coexist_internal.h"), "private/", "");
    replace_in_file(
        &format!("{dst}/esp_event.h"),
        r#"#include "freertos/FreeRTOS.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_event.h"),
        r#"#include "freertos/task.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_event.h"),
        r#"#include "freertos/queue.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_event.h"),
        r#"#include "freertos/semphr.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_system.h"),
        r#"#include "esp_idf_version.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_private/esp_wifi_private.h"),
        r#"#include "freertos/FreeRTOS.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_private/esp_wifi_private.h"),
        r#"#include "freertos/queue.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_private/wifi.h"),
        r#"#include "freertos/FreeRTOS.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_private/wifi.h"),
        r#"#include "freertos/queue.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_task.h"),
        r#"#include "freertos/FreeRTOS.h""#,
        r#""#,
    );
    replace_in_file(
        &format!("{dst}/esp_task.h"),
        r#"#include "freertos/FreeRTOSConfig.h""#,
        r#""#,
    );

    report_bt_os_adapter_changes(&idf_path, &previous_version, &bt_sources);

    // update version file
    let version = idf_version();
    log::info!("ESP-IDF version {}", &version);

    fs::write("version", &version).unwrap();
}

/// Returns the ESP-IDF sources (relative to `IDF_PATH`) that define the BT OS adapter
/// declarations esp-radio mirrors by hand.
fn process(chip: &str) -> Vec<String> {
    log::info!("Processing {chip}");

    // clean
    log::info!("Clean");
    remove_dir_all("./helper_project/build");
    remove_file("./helper_project/sdkconfig");
    remove_file("./helper_project/sdkconfig.defaults");
    remove_file("./helper_project/sdkconfig.old");

    // build
    log::info!("Build");

    let idf_path = std::env::var("IDF_PATH").unwrap();
    let has_wifi = Path::new(&format!("{idf_path}/components/esp_wifi/lib/{chip}")).exists();
    let bt_target = bt_target(&idf_path, chip);
    let has_bt = Path::new(&format!("{idf_path}/components/bt/include/{bt_target}")).exists();
    let sdkconfig_defaults: String = fs::read_to_string("./patch/sdkconfig.defaults")
        .unwrap()
        .lines()
        .filter(|line| {
            if line.starts_with("CONFIG_BT_") {
                has_bt
            } else if line.starts_with("CONFIG_WPA_")
                || line.starts_with("CONFIG_ESP_WIFI_")
                || line.starts_with("CONFIG_ESP32_WIFI_")
                || line.starts_with("CONFIG_MBEDTLS_")
            {
                has_wifi
            } else {
                true
            }
        })
        .map(|line| format!("{line}\n"))
        .collect();
    fs::write("./helper_project/sdkconfig.defaults", sdkconfig_defaults).unwrap();

    let target_arg = format!("-DIDF_TARGET={chip}");
    build("helper_project", &["--preview", &target_arg, "build"]);
    remove_file("./helper_project/sdkconfig.defaults");

    let sdkconfig = fs::read_to_string("./helper_project/build/config/sdkconfig.h").unwrap();
    let has_cfg = |name: &str| sdkconfig.contains(&format!("#define {name} 1"));
    let has_wifi = has_cfg("CONFIG_SOC_WIFI_SUPPORTED");
    let has_bt = has_cfg("CONFIG_SOC_BT_SUPPORTED");
    let is_xtensa = has_cfg("CONFIG_IDF_TARGET_ARCH_XTENSA");

    let dst = format!("./libs/{chip}/");
    remove_dir_all(&dst);
    mk_dir(&dst);

    if has_wifi {
        log::info!("Create libregulatory.a");
        ar(
            is_xtensa,
            "helper_project",
            &[
                &format!("../{dst}/libregulatory.a"),
                "./build/esp-idf/esp_wifi/CMakeFiles/__idf_esp_wifi.dir/regulatory/esp_wifi_regulatory.c.obj",
            ],
        );
    }

    // copy static libraries
    log::info!("Copy static libraries");

    // the printf compat library
    copy_file(
        "./helper_project/build/esp-idf/main/libprintf.a",
        &format!("{dst}/libprintf.a"),
    );

    // the just built supplicant
    if has_wifi {
        copy_file(
            "./helper_project/build/esp-idf/wpa_supplicant/libwpa_supplicant.a",
            &format!("{dst}/libwpa_supplicant.a"),
        );
    }

    // blobs from ESP-IDF installation
    // phy
    for lib in ["libphy.a", "librtc.a", "libbtbb.a"] {
        let src = format!("{idf_path}/components/esp_phy/lib/{chip}/{lib}");
        if Path::new(&src).exists() {
            copy_file(&src, &format!("{dst}/{lib}"));
        }
    }

    // wifi
    if has_wifi {
        copy_files(&format!("{idf_path}/components/esp_wifi/lib/{chip}"), &dst);
    }

    // coex
    copy_file(
        &format!("{idf_path}/components/esp_coex/lib/{chip}/libcoexist.a"),
        &format!("{dst}/libcoexist.a"),
    );

    // bt
    let bt_target = has_bt.then_some(bt_target);
    if let Some(bt_target) = &bt_target {
        let bt_lib_dir = [
            format!(
                "{idf_path}/components/bt/controller/lib_{bt_target}/{bt_target}-bt-lib/{chip}"
            ),
            format!("{idf_path}/components/bt/controller/lib_{bt_target}/{bt_target}-bt-lib"),
            format!("{idf_path}/components/bt/controller/lib_{bt_target}/{chip}"),
            format!("{idf_path}/components/bt/controller/lib_{bt_target}_family/{chip}"),
        ]
        .into_iter()
        .find(|dir| Path::new(dir).is_dir())
        .unwrap_or_else(|| panic!("Unknown chip to copy bt libs: {chip}"));

        for entry in fs::read_dir(&bt_lib_dir).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if name.starts_with("lib") && name.ends_with(".a") && !name.ends_with("_flash.a") {
                copy_file(&format!("{bt_lib_dir}/{name}"), &format!("{dst}/{name}"));
            }
        }
    }

    // copy headers
    log::info!("Copy chip specific headers");
    let dst = format!("./include/{chip}/");
    remove_dir_all(&dst);
    mk_dir(&dst);

    copy_files(
        &format!("{idf_path}/components/esp_phy/{chip}/include"),
        &format!("{dst}"),
    );
    if let Some(bt_target) = &bt_target {
        copy_files(
            &format!("{idf_path}/components/bt/include/{bt_target}/include"),
            &format!("{dst}"),
        );
    }
    copy_file(
        "./helper_project/build/config/sdkconfig.h",
        &format!("{dst}/sdkconfig.h"),
    );
    copy_file(
        &format!("{idf_path}/components/soc/{chip}/include/soc/soc_caps.h"),
        &format!("{dst}/soc/soc_caps.h"),
    );
    copy_file(
        &format!("{idf_path}/components/soc/{chip}/include/soc/periph_defs.h"),
        &format!("{dst}/soc/periph_defs.h"),
    );
    copy_file(
        &format!("{idf_path}/components/soc/{chip}/include/soc/interrupts.h"),
        &format!("{dst}/soc/interrupts.h"),
    );
    copy_file(
        &format!("{idf_path}/components/soc/{chip}/include/soc/clk_tree_defs.h"),
        &format!("{dst}/soc/clk_tree_defs.h"),
    );
    let mut bt_sources = Vec::new();
    if let Some(bt_target) = &bt_target {
        replace_in_file(
            &format!("{dst}/esp_bt.h"),
            r#"#include "esp_task.h""#,
            r#""#,
        );
        replace_in_file(
            &format!("{dst}/esp_bt.h"),
            r#"#include "../../../../controller/"#,
            r#"//#include "../../../../controller/"#,
        );
        replace_in_file(
            &format!("{dst}/esp_bt.h"),
            r#"#include "../../../controller/"#,
            r#"//#include "../../../controller/"#,
        );

        let esp_bt = fs::read_to_string(format!("{dst}/esp_bt.h")).unwrap();
        for (sub, header) in [
            ("btdm_common", "btdm_user_cfg.h"),
            ("ble", "ble_user_cfg.h"),
            ("bredr", "bredr_user_cfg.h"),
        ] {
            if esp_bt.contains(header) {
                copy_file(
                    &format!(
                        "{idf_path}/components/bt/porting_btdm/controller/{sub}/include/{header}"
                    ),
                    &format!("{dst}/{header}"),
                );
            }
        }

        if esp_bt.contains("btdm_user_cfg.h") {
            bt_sources.push("components/bt/porting_btdm/controller/ble/src/ble.c".to_string());
            bt_sources.push(
                "components/bt/porting_btdm/controller/btdm_common/include/btdm_osal.h".to_string(),
            );
        } else {
            bt_sources.push(format!("components/bt/controller/{bt_target}/bt.c"));
        }
        if esp_bt.contains("nimble/nimble_npl.h") {
            for header in ["npl_freertos.h", "nimble_npl_os.h"] {
                bt_sources.push(format!(
                    "components/bt/porting/npl/freertos/include/nimble/{header}"
                ));
            }
        }
    }

    copy_file(
        &format!("{idf_path}/components/soc/{chip}/include/soc/soc.h"),
        &format!("{dst}/soc/soc.h"),
    );
    let reg_base_dir = if Path::new(&format!(
        "{idf_path}/components/soc/{chip}/register/soc/reg_base.h"
    ))
    .exists()
    {
        "register"
    } else {
        "include"
    };
    copy_file(
        &format!("{idf_path}/components/soc/{chip}/{reg_base_dir}/soc/reg_base.h"),
        &format!("{dst}/soc/reg_base.h"),
    );

    let soc_pmu_supported = has_cfg("CONFIG_SOC_PMU_SUPPORTED");
    if soc_pmu_supported {
        copy_file(
            &format!("{idf_path}/components/esp_hal_pmu/{chip}/include/hal/pmu_hal.h"),
            &format!("{dst}/hal/pmu_hal.h"),
        );
        copy_file(
            &format!("{idf_path}/components/esp_hal_pmu/{chip}/include/hal/pmu_ll.h"),
            &format!("{dst}/hal/pmu_ll.h"),
        );
        copy_file(
            &format!("{idf_path}/components/soc/{chip}/register/soc/pmu_struct.h"),
            &format!("{dst}/soc/pmu_struct.h"),
        );
        copy_file(
            &format!(
                "{idf_path}/components/esp_hw_support/port/{chip}/private_include/pmu_param.h"
            ),
            &format!("{dst}/pmu_param.h"),
        );
        copy_file(
            &format!(
                "{idf_path}/components/esp_hw_support/port/{chip}/private_include/pmu_bit_defs.h"
            ),
            &format!("{dst}/pmu_bit_defs.h"),
        );
        copy_file(
            &format!("{idf_path}/components/soc/{chip}/register/soc/pmu_reg.h"),
            &format!("{dst}/soc/pmu_reg.h"),
        );
    }

    let modem_lock_is_independent = has_cfg("CONFIG_SOC_MODEM_CLOCK_IS_INDEPENDENT");
    if modem_lock_is_independent {
        copy_file(
            &format!("{idf_path}/components/soc/{chip}/include/modem/modem_syscon_struct.h"),
            &format!("{dst}/modem/modem_syscon_struct.h"),
        );
        copy_file(
            &format!("{idf_path}/components/soc/{chip}/include/modem/modem_lpcon_struct.h"),
            &format!("{dst}/modem/modem_lpcon_struct.h"),
        );
        copy_file(
            &format!("{idf_path}/components/hal/{chip}/include/hal/modem_lpcon_ll.h"),
            &format!("{dst}/hal/modem_lpcon_ll.h"),
        );
        copy_file(
            &format!("{idf_path}/components/hal/{chip}/include/hal/modem_syscon_ll.h"),
            &format!("{dst}/hal/modem_syscon_ll.h"),
        );
    }

    bt_sources
}

/// esp-radio mirrors the BT controller's OS adapter structs, their version and magic
/// constants, and the controller's `extern` functions by hand. ESP-IDF keeps them private
/// in the controller sources, so print every one of them that changed since the previous
/// ESP-IDF version for whoever updates esp-radio.
fn report_bt_os_adapter_changes(
    idf_path: &str,
    previous_version: &str,
    sources: &BTreeMap<String, Vec<String>>,
) {
    let Some(previous_rev) = idf_git_rev(previous_version) else {
        eprintln!("WARNING: can't parse the ESP-IDF revision from `version`, skipping the BT OS adapter check");
        return;
    };
    let rev_exists = std::process::Command::new("git")
        .args(["-C", idf_path, "rev-parse", "--verify", "--quiet"])
        .arg(format!("{previous_rev}^{{commit}}"))
        .output()
        .is_ok_and(|output| output.status.success());
    if !rev_exists {
        eprintln!(
            "WARNING: ESP-IDF revision {previous_rev} isn't in {idf_path}, skipping the BT OS adapter check. Fetch it and run again to see what esp-radio needs to update."
        );
        return;
    }

    let mut changed = false;
    for (source, chips) in sources {
        let current = fs::read_to_string(format!("{idf_path}/{source}")).unwrap_or_default();
        let Some(previous) = git_show(idf_path, previous_rev, source) else {
            eprintln!(
                "WARNING: {source} ({}) is new since ESP-IDF {previous_rev}, write its esp-radio OS adapter by hand",
                chips.join(", ")
            );
            changed = true;
            continue;
        };

        let previous = c_decls(&previous);
        let current = c_decls(&current);
        let mut report = String::new();
        for (name, old) in &previous {
            match current.get(name) {
                None => report.push_str(&format!("  removed {name}\n{}", indent(old, "    - "))),
                Some(new) if normalize(old) != normalize(new) => {
                    report.push_str(&format!("  changed {name}\n{}", line_diff(old, new)))
                }
                Some(_) => {}
            }
        }
        for (name, new) in &current {
            if !previous.contains_key(name) {
                report.push_str(&format!("  added {name}\n{}", indent(new, "    + ")));
            }
        }

        if !report.is_empty() {
            eprintln!(
                "WARNING: BT OS adapter declarations in {source} ({}) changed since ESP-IDF {previous_rev}:\n{report}",
                chips.join(", ")
            );
            changed = true;
        }
    }

    if changed {
        eprintln!("WARNING: update the matching hand-written declarations in esp-radio");
    }
}

/// `idf.py --version` prints `git describe` output, e.g. `ESP-IDF v6.1-255-g4dbfecac7e3`.
fn idf_git_rev(version: &str) -> Option<&str> {
    let describe = version.split_whitespace().last()?;
    let describe = describe.strip_suffix("-dirty").unwrap_or(describe);
    Some(
        describe
            .rsplit_once("-g")
            .map_or(describe, |(_, hash)| hash),
    )
}

fn git_show(repo: &str, rev: &str, path: &str) -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["-C", repo, "show", &format!("{rev}:{path}")])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Collects the version and magic `#define`s, the struct definitions and the `extern`
/// declarations of a C source, keyed by name.
fn c_decls(content: &str) -> BTreeMap<String, String> {
    let mut decls = BTreeMap::new();
    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(rest) = line.strip_prefix("#define ") {
            let name = rest.split_whitespace().next().unwrap_or("");
            if name.contains("VERSION")
                || name.contains("MAGIC")
                || name == "OSI_FUNCS_TIME_BLOCKING"
            {
                decls.insert(name.to_string(), line.to_string());
            }
        } else if (line.starts_with("struct ") || line.starts_with("typedef struct"))
            && line.trim_end().ends_with('{')
            && !line.contains('=')
        {
            let start = i;
            while i < lines.len() && !lines[i].starts_with('}') {
                i += 1;
            }
            let end = i.min(lines.len() - 1);
            let name = if line.starts_with("typedef") {
                lines[end]
                    .trim_start_matches('}')
                    .trim()
                    .trim_end_matches(';')
                    .to_string()
            } else {
                line.trim_end_matches('{').trim().to_string()
            };
            decls.insert(name, lines[start..=end].join("\n"));
        } else if line.starts_with("extern ") && !line.starts_with("extern \"C\"") {
            let start = i;
            while i < lines.len() && !lines[i].contains(';') {
                i += 1;
            }
            let end = i.min(lines.len() - 1);
            let decl = lines[start..=end].join("\n");
            let name = decl
                .split('(')
                .next()
                .and_then(|head| head.split(|c: char| c.is_whitespace() || c == '*').last())
                .unwrap_or("")
                .trim_end_matches(';')
                .to_string();
            decls.insert(format!("extern {name}"), decl);
        }
        i += 1;
    }
    decls
}

/// Drops comments and whitespace differences, which don't change the ABI.
fn normalize(decl: &str) -> Vec<String> {
    decl.lines()
        .map(|line| {
            let line = line.split("//").next().unwrap();
            let line = match (line.find("/*"), line.find("*/")) {
                (Some(start), Some(end)) if start < end => {
                    format!("{}{}", &line[..start], &line[end + 2..])
                }
                _ => line.to_string(),
            };
            line.split_whitespace().collect::<Vec<_>>().join(" ")
        })
        .filter(|line| !line.is_empty())
        .collect()
}

fn indent(text: &str, prefix: &str) -> String {
    text.lines()
        .map(|line| format!("{prefix}{line}\n"))
        .collect()
}

fn line_diff(old: &str, new: &str) -> String {
    let old: Vec<&str> = old.lines().collect();
    let new: Vec<&str> = new.lines().collect();
    let mut lcs = vec![vec![0usize; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            lcs[i][j] = if old[i].trim() == new[j].trim() {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }

    let mut out = String::new();
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i].trim() == new[j].trim() {
            out.push_str(&format!("      {}\n", old[i]));
            i += 1;
            j += 1;
        } else if j < new.len() && (i == old.len() || lcs[i][j + 1] >= lcs[i + 1][j]) {
            out.push_str(&format!("    + {}\n", new[j]));
            j += 1;
        } else {
            out.push_str(&format!("    - {}\n", old[i]));
            i += 1;
        }
    }
    out
}

fn remove_dir_all(path: &str) {
    let cwd = env::current_dir().unwrap();
    fs::remove_dir_all(windows_safe_path(&cwd.join(path))).ok();
}

fn remove_file(path: &str) {
    let cwd = env::current_dir().unwrap();
    fs::remove_file(windows_safe_path(&cwd.join(path))).ok();
}

fn copy_file(from: &str, to: &str) {
    let cwd = env::current_dir().unwrap();
    std::fs::create_dir_all(windows_safe_path(&cwd.join(to)).parent().unwrap()).unwrap();
    fs::copy(
        windows_safe_path(&cwd.join(from)),
        windows_safe_path(&cwd.join(to)),
    )
    .expect(&format!("Unable to copy {from} to {to}"));
    set_file_mode(&windows_safe_path(&cwd.join(to)));
}

fn copy_files(from: &str, to: &str) {
    let cwd = env::current_dir().unwrap();

    log::debug!("Copy from path {:?}", windows_safe_path(&cwd.join(from)));
    fs::create_dir_all(windows_safe_path(&cwd.join(to))).unwrap();
    let files: Vec<fs::DirEntry> = windows_safe_path(&cwd.join(from))
        .as_path()
        .read_dir()
        .expect("Unable to read dir")
        .map(|v| v.unwrap())
        .collect();

    let files: Vec<&fs::DirEntry> = files
        .iter()
        .filter(|v| v.file_type().unwrap().is_file())
        .collect();

    for file in files {
        let fname = file.file_name().into_string().unwrap();

        fs::copy(
            windows_safe_path(&cwd.join(from).join(&fname)),
            windows_safe_path(&cwd.join(to).join(&fname)),
        )
        .unwrap_or_else(|e| panic!("Unable to copy {from}/{fname} to {to}: {e}"));
        set_file_mode(&windows_safe_path(&cwd.join(to).join(&fname)));
    }
}

/// Some ESP-IDF blobs carry the executable bit, which `fs::copy` would carry over.
#[cfg(unix)]
fn set_file_mode(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
}

#[cfg(not(unix))]
fn set_file_mode(_path: &Path) {}

fn build(cwd: &str, args: &[&str]) {
    let mut adapted_args = Vec::new();
    #[cfg(target_os = "windows")]
    adapted_args.push("/c");
    #[cfg(target_os = "windows")]
    adapted_args.push("idf.py");
    adapted_args.extend_from_slice(args);
    let args = adapted_args;

    #[cfg(target_os = "windows")]
    let cmd = "cmd";

    #[cfg(not(target_os = "windows"))]
    let cmd = "idf.py";

    let cwd = windows_safe_path(&env::current_dir().unwrap().join(cwd));
    let output = std::process::Command::new(cmd)
        .args(args)
        .current_dir(cwd)
        .stdout(std::process::Stdio::inherit())
        .stdin(std::process::Stdio::inherit())
        .output()
        .expect("Unable to run command {cmd}");

    if !output.status.success() {
        eprintln!(
            "Failed to run build {}",
            str::from_utf8(&output.stderr).unwrap()
        );
        std::process::exit(output.status.code().unwrap_or(1));
    }
}

fn bt_target(idf_path: &str, chip: &str) -> String {
    let cmake = fs::read_to_string(format!("{idf_path}/components/bt/CMakeLists.txt")).unwrap();
    let symbol = format!("CONFIG_IDF_TARGET_{}", chip.to_ascii_uppercase());
    let lines: Vec<&str> = cmake.lines().map(str::trim).collect();
    lines
        .windows(2)
        .find_map(|pair| {
            let target = pair[1]
                .strip_prefix("set(TARGET_SRC_NAME \"")?
                .split_once('"')?
                .0;
            pair[0]
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .any(|word| word == symbol)
                .then(|| target.to_string())
        })
        .unwrap_or_else(|| chip.to_string())
}

fn ar(is_xtensa: bool, cwd: &str, args: &[&str]) {
    let ar = if is_xtensa {
        "xtensa-esp-elf-ar"
    } else {
        "riscv32-esp-elf-ar"
    };

    let mut args: Vec<&str> = Vec::from(args);
    args.insert(0, "-rc");

    let cwd = windows_safe_path(&env::current_dir().unwrap().join(cwd));
    let output = std::process::Command::new(ar)
        .args(args)
        .current_dir(cwd)
        .stdout(std::process::Stdio::inherit())
        .stdin(std::process::Stdio::inherit())
        .output()
        .expect("Unable to run command {cmd}");

    if !output.status.success() {
        println!(
            "Failed to run {} {}",
            ar,
            str::from_utf8(&output.stderr).unwrap()
        );
    }
}

fn idf_version() -> String {
    #[cfg(target_os = "windows")]
    let cmd = "cmd";
    #[cfg(target_os = "windows")]
    let args = vec!["/c", "idf.py", "--version"];

    #[cfg(not(target_os = "windows"))]
    let cmd = "idf.py";
    #[cfg(not(target_os = "windows"))]
    let args = vec!["--version"];

    let output = std::process::Command::new(cmd)
        .args(args)
        .output()
        .expect("Unable to run command {cmd}");

    if !output.status.success() {
        println!(
            "Failed to run esp-idf {}",
            str::from_utf8(&output.stderr).unwrap()
        );
    }

    let output = str::from_utf8(&output.stdout).unwrap();

    output.to_string()
}

fn mk_dir(p: &str) {
    let cwd = env::current_dir().unwrap();
    let p = windows_safe_path(&cwd.join(p));
    fs::create_dir_all(p).expect("Unable to create libs directory");
}

fn replace_in_file(p: &str, search: &str, replace: &str) {
    let cwd = env::current_dir().unwrap();
    let p = windows_safe_path(&cwd.join(p));

    let original = fs::read_to_string(&p).unwrap();
    let new = &original.replace(search, replace);
    fs::write(&p, new).unwrap();
}

/// Make the path "Windows"-safe
fn windows_safe_path(path: &Path) -> PathBuf {
    PathBuf::from(path.to_str().unwrap().to_string().replace("\\\\?\\", ""))
}
