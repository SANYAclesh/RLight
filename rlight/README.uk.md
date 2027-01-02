# RLight (бета)

[English](README.md)

Невелика програма для підсвітки пристроїв Razer на Windows. Rust + egui, без Electron і без облікового запису.

## Встановлення
Завантаж `RLight-Setup.exe` з розділу Releases і запусти. Спершу закрий Razer Synapse.
Інсталятор не має довіреного підпису, тому SmartScreen може попередити.

## Стан
Бета. Дані про пристрої взято з OpenRazer, більшість моделей не перевірено на залізі.
DeathAdder 3.5G та Orochi 2011 не керуються. Пристрої без підсвітки лише відображаються.

## Збірка
```
cargo test --lib
cargo build --release
makensis installer\rlight.nsi   # спершу створи папку dist
```
Власний підпис для свого ПК: `scripts\sign.ps1 -Path <файл>`.

## Ліцензія
GPL-2.0-or-later. Не пов'язано з Razer Inc.
