use std::fs::File;
use std::io::{BufReader, BufWriter, Write};

use std::collections::HashMap;

use xmltree::{Element, EmitterConfig, XMLNode};

pub struct EsetCfg {
    root: Element,
}

impl EsetCfg {
    pub fn new(source_config_file_name: &String) -> Self {
        let file = File::open(source_config_file_name).unwrap_or_else(|e| {
            panic!("Не вдалося відкрити XML файл {}: {}", source_config_file_name, e)
        });

        let root = Element::parse(BufReader::new(file)).unwrap_or_else(|e| {
            panic!("Не вдалося розібрати XML файл {}: {}", source_config_file_name, e)
        });

        EsetCfg { root }
    }

    /// Зберігає конфігурацію (`root`) у XML-файл. Наявний файл перезаписується.
    pub fn save(&self, target_config_file_name: &String) {
        let file = File::create(target_config_file_name).unwrap_or_else(|e| {
            panic!("Не вдалося створити XML файл {}: {}", target_config_file_name, e)
        });
        let mut writer = BufWriter::new(file);

        let config = EmitterConfig::new()
            .perform_indent(true)
            .indent_string(" ");

        self.root.write_with_config(&mut writer, config).unwrap_or_else(|e| {
            panic!("Не вдалося записати XML файл {}: {}", target_config_file_name, e)
        });

        writer.flush().unwrap_or_else(|e| {
            panic!("Не вдалося записати XML файл {}: {}", target_config_file_name, e)
        });
    }

    /// Кореневий елемент XML-конфігурації
    pub fn root(&self) -> &Element {
        &self.root
    }

    /// Кореневий елемент XML-конфігурації (для змін)
    pub fn root_mut(&mut self) -> &mut Element {
        &mut self.root
    }

    /// Вузол правил, еквівалент XPath:
    /// `./PRODUCT[@NAME='endpoint']/ITEM[@NAME='plugins']/ITEM[@NAME='01000e00']/ITEM[@NAME='settings']/ITEM[@NAME='rules']`
    ///
    /// Панікує, якщо вузол відсутній або знайдено більше одного.
    pub fn rules_node(&self) -> &Element {
        let indices = self.rules_node_indices();
        let mut node = &self.root;
        for i in indices {
            node = node.children[i].as_element().unwrap();
        }
        node
    }

    /// Те саме, що [`rules_node`](Self::rules_node), але для змін.
    pub fn rules_node_mut(&mut self) -> &mut Element {
        let indices = self.rules_node_indices();
        let mut node = &mut self.root;
        for i in indices {
            node = node.children[i].as_mut_element().unwrap();
        }
        node
    }

    /// Замінює вміст вузла правил: видаляє всі дочірні елементи й додає
    /// по одному правилу `ITEM` на кожен носій із `devices_list`
    /// (ключ — назва правила, значення — серійний номер), а після них —
    /// загальні правила з `FINAL_RULES` (сканери, принтери, заборона решти).
    ///
    /// Правила нумеруються послідовно з 1: спочатку носії в порядку
    /// сортування за назвою (щоб результат був однаковим при кожному
    /// запуску), далі — загальні правила.
    pub fn set_device_rules(&mut self, devices_list: &HashMap<String, String>) {
        let rules = self.rules_node_mut();
        rules.children.clear();

        let mut devices: Vec<(&String, &String)> = devices_list.iter().collect();
        devices.sort();

        let device_rules = devices
            .into_iter()
            .map(|(name, serial)| (name.as_str(), "0", "0", serial.as_str()));
        let final_rules = Self::FINAL_RULES
            .iter()
            .map(|&(name, event, action)| (name, event, action, ""));

        for (index, (name, event, action, serial)) in device_rules.chain(final_rules).enumerate() {
            let rule = Self::rule(&(index + 1).to_string(), name, event, action, serial);
            rules.children.push(XMLNode::Element(rule));
        }
    }

    /// Загальні правила, що додаються після правил для носіїв:
    /// (назва, event, action).
    const FINAL_RULES: [(&'static str, &'static str, &'static str); 3] = [
        ("Scanners", "6", "0"),
        ("Printers", "2", "0"),
        ("Deny All", "C8", "1"),
    ];

    /// Створює елемент правила.
    fn rule(item_name: &str, name: &str, event: &str, action: &str, serial: &str) -> Element {
        fn node(name: &str, typ: &str, value: &str) -> XMLNode {
            let mut el = Element::new("NODE");
            el.attributes.insert("NAME".into(), name.into());
            el.attributes.insert("TYPE".into(), typ.into());
            el.attributes.insert("VALUE".into(), value.into());
            XMLNode::Element(el)
        }
        fn deleted_item(name: &str) -> XMLNode {
            let mut el = Element::new("ITEM");
            el.attributes.insert("NAME".into(), name.into());
            el.attributes.insert("DELETE".into(), "1".into());
            XMLNode::Element(el)
        }

        let mut item = Element::new("ITEM");
        item.attributes.insert("NAME".into(), item_name.into());
        item.children = vec![
            node("name", "string", name),
            node("enabled", "number", "1"),
            node("event", "number", event),
            node("action", "number", action),
            node("severity", "number", "0"),
            node("criteria", "number", "1"),
            deleted_item("userIDList"),
            deleted_item("ProcessList"),
            node("vendor", "string", ""),
            node("model", "string", ""),
            node("serial", "string", serial),
            node("groupGuid", "string", ""),
            node("timeslotId", "string", ""),
            node("notifyUser", "number", "1"),
        ];
        item
    }

    /// Шлях до вузла правил: (тег, значення атрибута NAME) для кожного кроку.
    const RULES_PATH: [(&'static str, &'static str); 5] = [
        ("PRODUCT", "endpoint"),
        ("ITEM", "plugins"),
        ("ITEM", "01000e00"),
        ("ITEM", "settings"),
        ("ITEM", "rules"),
    ];

    /// Знаходить усі збіги шляху `RULES_PATH` (як XPath) і повертає
    /// послідовність індексів у `children` до єдиного знайденого вузла.
    fn rules_node_indices(&self) -> Vec<usize> {
        fn walk(node: &Element, step: usize, path: &mut Vec<usize>, found: &mut Vec<Vec<usize>>) {
            if step == EsetCfg::RULES_PATH.len() {
                found.push(path.clone());
                return;
            }
            let (tag, name) = EsetCfg::RULES_PATH[step];
            for (i, child) in node.children.iter().enumerate() {
                if let Some(el) = child.as_element() {
                    if el.name == tag && el.attributes.get("NAME").map(String::as_str) == Some(name) {
                        path.push(i);
                        walk(el, step + 1, path, found);
                        path.pop();
                    }
                }
            }
        }

        let mut found = Vec::new();
        walk(&self.root, 0, &mut Vec::new(), &mut found);

        match found.len() {
            0 => panic!("У конфігурації не знайдено вузол правил (ITEM[@NAME='rules'])"),
            1 => found.pop().unwrap(),
            n => panic!("У конфігурації знайдено {} вузлів правил, очікувався один", n),
        }
    }
}
