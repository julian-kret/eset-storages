pub mod storages;
pub mod eset;

use std::env;
use crate::storages::storage_list_form_csv;


fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 4 { panic!("Not enough arguments!") }

    let storages_list_file_name = &args[1];
    let source_config_file_name = &args[2];
    let target_config_file_name = &args[3];

    println!("Список носіїв: {}", storages_list_file_name);
    println!("Початкова конфігурація {}", source_config_file_name);
    println!("Результат {}", target_config_file_name);

    // Отримуємо список носіїв
    let devices_list = storage_list_form_csv(&storages_list_file_name);

    let mut cfg = eset::EsetCfg::new(source_config_file_name);
    cfg.set_device_rules(&devices_list);
    cfg.save(target_config_file_name);
}
