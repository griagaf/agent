# Проба дерева UI Automation

Проба читает выбранное открытое окно Windows по десятичному HWND и сохраняет
`mentor_core::Observation` в JSON. Сборка и запуск из этой папки в Windows PowerShell:

```powershell
cargo build --locked
Get-Process | Where-Object MainWindowTitle |
    Select-Object ProcessName, MainWindowHandle, MainWindowTitle

$window = (Get-Process charmap | Where-Object MainWindowHandle | Select-Object -First 1)
.\measure.ps1 -Executable .\target\debug\uia-tree-spike.exe -Windows @{
    charmap = $window.MainWindowHandle.ToInt64()
}
```

Для нескольких сценариев передайте словарь «метка → HWND». Если у процесса несколько
окон, берите HWND нужного окна из инструмента Win32, который перечисляет окна
по заголовкам. Для сравнимых замеров выводите выбранное окно на передний план
и дождитесь загрузки. В Chrome для проверки содержимого страниц можно включить
`Native APIs` и `Web Contents` в `chrome://accessibility` и отдельно проверить,
что в CSV есть хотя бы один `document`. [Документация Chromium](https://chromium.googlesource.com/chromium/src/+/main/docs/accessibility/overview.md#tools-for-inspecting-the-accessibility-tree)

Скрипт пишет `observations/<время>/`: один JSON на окно и общий `measurements.csv`.
У замера конкретного окна есть лимит в 30 секунд. CSV содержит время в
миллисекундах, количество сохранённых и именованных элементов, долю с именем,
`TreeQuality` и число документов. Время включает получение метаданных окна,
инициализацию COM, запрос и обход кеша UIA. Запуск процесса и запись JSON
из замера исключены.

Проба берёт Control View, сохраняет именованные элементы и элементы с нажимаемой
ролью. Пропущенные контейнеры сворачиваются до ближайшего сохранённого родителя.
`good` означает, что как минимум половина сохранённых элементов имеет и имя,
и известную роль. `sparse` означает меньшую долю, `empty` — отсутствие элементов.
Эта оценка описывает полученные элементы. Колонка `documents` позволяет отдельно
проверить, появилось ли содержимое веб-страницы.

Значения полей остаются `null`. Проба читает имена и заголовки окон, поэтому
используйте тестовые окна. Папка `observations/` исключена из Git.

## Проба низкоуровневых хуков ввода

Из этой же папки в Windows PowerShell:

```powershell
New-Item -ItemType Directory -Force observations | Out-Null
cargo run --locked --bin input-hook-spike |
    Set-Content -Encoding UTF8 observations/input-hooks.log
```

Появится окно с двумя тестовыми кнопками. Оставьте его на переднем плане и
дождитесь автоматического завершения. Проба отправляет 100 помеченных щелчков
поочерёдно по кнопкам и сравнивает `HWND` из `ElementFromPoint` с ожидаемым.
Один тестовый F24 подтверждает доставку через `WH_KEYBOARD_LL`. Хук читает
только метку тестового события, а код клавиши и текст не сохраняются.

В журнале есть строка на каждый щелчок, количество совпадений и медианы.
`event_ms` — время от метки Win32 до чтения события, `dispatch_us` — от
callback хука до чтения события, `injection_us` — от тестового вызова
`SendInput` до чтения. `uia_us` измеряет поиск элемента и чтение его `HWND`.
Потеря фокуса, тайм-аут или несовпадение дают ненулевой код завершения.
