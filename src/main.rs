mod templates;

use console::Style;
use dialoguer::{Select, theme::ColorfulTheme};

const ASCII_ART: &str = r#"
__      ______ _______       _____ ______ _____   _____ 
\ \    / / __ \__   __|/\   / ____|  ____|  __ \ / ____|
 \ \  / / |  | | | |  /  \ | |  __| |__  | |__) | (___  
  \ \/ /| |  | | | | / /\ \| | |_ |  __| |  _  / \___ \ 
   \  / | |__| | | |/ ____ \ |__| | |____| | \ \ ____) |
    \/   \____/  |_/_/    \_\_____|______|_|  \_\_____/ 
                                                        
                  by imurra and VOTAGERS TEAM
"#;

fn main() {
    let cyan = Style::new().cyan();
    println!("{}", cyan.apply_to(ASCII_ART));

    let selections = &[
        "1. Go gRPC Mock Project",
        "2. Rust gRPC Mock Project",
        "3. Laravel Rust Project",
        "4. Laravel Go Project",
        "5. Spring Boot gRPC Mock Project",
        "6. Spring Boot REST Mock Project",
        "Exit",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a tool template to run (j: down, k: up, Enter: select)")
        .default(0)
        .items(&selections[..])
        .interact()
        .unwrap();

    match selection {
        0 => templates::go_grpc_mock::run(),
        1 => templates::rust_grpc_mock::run(),
        2 => templates::laravel_rust::run(),
        3 => templates::laravel_go::run(),
        4 => templates::springboot_grpc_mock::run(),
        5 => templates::springboot_rest_mock::run(),
        6 => println!("Exiting..."),
        _ => unreachable!(),
    }
}
