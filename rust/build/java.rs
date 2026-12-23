use std::{fs, path::PathBuf};

pub fn setup_java(base: PathBuf) {
    let resources = base.join("resources");
    let jassets = resources.join("jassets");

    let mut java_path = base;
    java_path.pop();
    let java_path = java_path.join("java");

    let starmc_jar = java_path
        .join("patchbukkit")
        .join("build")
        .join("libs")
        .join("starmc.jar");

    if !starmc_jar.exists() {
        panic!(
            "Failed to find starmc.jar, build the java library first by running `./gradlew build` in the java directory!"
        );
    }

    fs::create_dir_all(&jassets).unwrap();
    let dest_starmc = jassets.join("starmc.jar");
    fs::copy(&starmc_jar, &dest_starmc)
        .map_err(|err| format!("Failed to copy starmc.jar to resources/jassets: {err:?}"))
        .unwrap();
}
