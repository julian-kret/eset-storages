use std::collections::HashMap;

pub fn storage_list_form_csv(storages_list_file_name: &String) -> HashMap<String, String> {

    let mut result_map: HashMap<String, String> = HashMap::new();

    let mut csv_data = csv::ReaderBuilder::new()
        .delimiter(b',')
        .has_headers(true)
        .flexible(true)
        .from_path(storages_list_file_name)
        .expect("Не вдалося відкрити CSV файл");

    let headers = csv_data.headers()
        .expect("Не вдалося прочитати заголовки");

    // Знаходимо індекси (позиції) необхідних пролів
    let mut rule_name_index: Option<usize> = None;
    let mut serial_id_index: Option<usize> = None;
    for (index, field) in headers.iter().enumerate() {
        if field == "Rule Name" {rule_name_index = Some(index)}
        else if field == "Serial ID" {serial_id_index = Some(index)}
    }
    if rule_name_index == None || serial_id_index == None {panic!("Невідповідний формат файлу {}",storages_list_file_name)}

    let rule_name_index = rule_name_index.unwrap();
    let serial_id_index = serial_id_index.unwrap();

    for record_result in csv_data.records() {
        let record = record_result.expect("Помилка читання рядка CSV");

        let id: String = record.get(rule_name_index).unwrap_or_default().to_string();
        let serial: String = record.get(serial_id_index).unwrap_or_default().to_string();

        result_map.insert(id, serial);
    }

    return result_map;
} // fn storage_list_form_csv()
