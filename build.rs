fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent-dark".into());
    slint_build::compile_with_config("ui/shell.slint", config).expect("compilation des fichiers Slint");
}
