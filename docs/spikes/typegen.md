# Проба 0.6. Генерация типов для фронтенда (S2-04)

Сравнили `tauri-specta` 2.0.0-rc.29 и `ts-rs` 12.0.1 на текущих
Serde-объявлениях `PlanStep`, `Action`, `Key`, `Condition` и их зависимостях.
Сборка [пробы](../../spikes/typegen/build.rs) берёт объявления из ядра в
`OUT_DIR` и добавляет им оба derive. Черновой `View` и команда
`current_view` определены в отдельном пакете пробы.

| Проверка | tauri-specta | ts-rs и ручной клиент |
|---|---|---|
| `View` и перечисления с данными | Типы и вызов `commands.currentView` в одном файле | Типы раскладываются по файлам. Имя команды и аргумент `stepId` записаны в клиенте вручную. |
| `Key::Char('Ж')` | `{ char: string }` | `{ char: string }` |
| `Condition::All` с вложенным `Any` | Рекурсивное объединение по `type` | Рекурсивное объединение по `type` |
| Поля с `#[serde(default)]` | На входе поля можно опустить. На выходе они присутствуют. | Один выходной тип с обязательными полями. Для сокращённого входа понадобятся отдельные типы или настройки. |
| `AppId` с `#[serde(transparent)]` | `string` | `string`, при генерации есть предупреждение о непрочитанном атрибуте |
| Vue-потребитель с `vue-tsc` | Прошёл | Прошёл |

Rust сериализует [контрольный шаг](../../spikes/typegen/sample.json), а
`vue-tsc` проверяет полученный объект на совместимость с обоими выходными
типами. В [проверке фаз](../../spikes/typegen/contract-check.ts) сокращённый
вход проходит только как Specta-тип десериализации. Tauri MockRuntime
обрабатывает команду `current_view` с аргументом `stepId`. Отдельный Rust-тест
подтверждает, что `"Ж"` принимается как `char`, а `"ЖЖ"` отклоняется,
хотя оба генератора допускают эти значения на уровне TypeScript.

Для S4-03 выбрали [tauri-specta](../adr/0005-typegen.md). Версия пробы
совместима с Tauri 2.12.4 из основного проекта. Проверка охватывает одну
команду и типы шага. События и запуск в настоящем WebView в пробу не входили.

## Воспроизведение

Из корня репозитория в PowerShell:

```powershell
bun install --cwd app --frozen-lockfile
bun install --cwd spikes/typegen --frozen-lockfile
cargo run --manifest-path spikes/typegen/Cargo.toml --target-dir target
cargo test --manifest-path spikes/typegen/Cargo.toml --target-dir target
app/node_modules/.bin/vue-tsc.exe -p spikes/typegen/tsconfig.json --noEmit
```

Файлы в `spikes/typegen/generated/` создаются заново. Версии генераторов
закреплены в манифесте пробы, её транзитивный Cargo.lock локальный.
