use std::{env, path::Path, rc::Rc, time::{Duration, Instant}};

use nlf_core::{compiler::resolvers::{FileSystemModuleResolver, ModuleResolver}, loader::{Loader, LoaderRef}, manifest::{ManifestSearchResult, search_manifest}, package_manager::{create_project, install_packages, publish_package}, vm::{self, Frame, Heap, Local, Value, create_vm}};
use clap::{Parser, Subcommand};
use inline_colorization::*;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    file: Option<String>,
    #[arg(long)]
    test_program: bool,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
    extra: Vec<String>,
    #[command(subcommand)]
    command: Option<Commands>
}

#[derive(Subcommand, Debug)]
enum Commands {
    #[cfg(not(target_arch = "wasm32"))]
    #[command(name = "run-tests")]
    Tests,
    #[command(aliases = ["i", "add"])]
    Install {
        packages: Vec<String>
    },
    #[command(aliases = ["uni", "remove", "rm"])]
    Uninstall {
        packages: Vec<String>
    },
    Init,
    Publish,
    Benchmark {
        file: Option<String>,
        #[arg(long, default_value = "10")]
        runs: usize
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Some(command) = cli.command {
        match command {
            #[cfg(not(target_arch = "wasm32"))]
            Commands::Tests => {
                if cfg!(not(target_arch = "wasm32")) {
                    nlf_core::tests::run_tests(Path::new("core/tests"));
                    return;
                } else {
                    panic!("Tests are not supported in the browser")
                }
            },
            Commands::Install { packages } => {
                let _ = install_packages(packages).await;
            }
            Commands::Uninstall { packages: _ } => {
                todo!()
            },
            Commands::Init => {
                create_project();
            }
            Commands::Publish => {
                publish_package().await.unwrap();
            }
            Commands::Benchmark { file, runs } => {
                let loader = create_loader(file);

                let local_count = {
                    let loader = loader.0.borrow_mut();
                    let vm = loader.vm.borrow_mut();
                    vm.frames[0].locals.len()
                };

                let mut times = vec![];
                
                for _ in 0..runs {
                    {
                        let loader = loader.0.borrow_mut();
                        let mut vm = loader.vm.borrow_mut();
                        let mut locals = Vec::new();
                        locals.resize(local_count, Local::Value(Value::Void));
                        vm.frames = vec![
                            Frame {
                                module_id: 0,
                                ip: 0,
                                locals,
                                closure: None,
                                import: None
                            }
                        ];
                        vm.heap = Default::default();
                    }
                    let start = Instant::now();
                    loader.run_main();
                    let elapsed = start.elapsed();
                    times.push(elapsed);
                }

                let min = times.iter().min().unwrap();
                let max = times.iter().max().unwrap();
                
                let mean = Duration::from_nanos_u128(times.iter().map(|duration| duration.as_nanos()).reduce(|duration, accumulator| accumulator + duration).unwrap() / times.len() as u128);

                println!("{style_bold}{style_underline}Results:{style_reset}");
                println!("{color_white}  Min: {color_yellow}{:#.2?}{color_reset}", min);
                println!("{color_white}  Max: {color_yellow}{:#.2?}{color_reset}", max);
                println!("{color_white}  Mean: {color_yellow}{:#.2?}{color_reset}", mean);
            }
        }
        return;
    }

    if cli.test_program {
        vm::programs::run_imports_test_program();
        return;
    }

    let loader = create_loader(cli.file);

    loader.run_main();
}

fn create_loader(file: Option<String>) -> LoaderRef {
    let mut file = if let Some(value) = file { value } else { String::from("core/src/program/main.nlf") };

    let mut process_path = env::current_dir().unwrap();

    if let Ok(ManifestSearchResult { manifest, location }) = search_manifest(env::current_dir().unwrap()) {
        // If we run `nlf .`, launch the entry point defined in nlf.toml
        if file == "." {
            file = manifest.package.entry_point;
            process_path = location.parent().unwrap().to_path_buf();
        }
    }

    let resolver: Rc<dyn ModuleResolver> = Rc::new(FileSystemModuleResolver {
        process_path
    });

    Loader::new(file, resolver)
}