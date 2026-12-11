# Сохранённые наблюдения UI Automation

18 снимков из пробы Windows 11. Каждый JSON читается как `mentor_core::Observation`.
У больших деревьев сохранены подмножества элементов со всеми предками. Роли,
прямоугольники, номера окон, идентификаторы элементов и исходный `TreeQuality`
сохранены.

| Файл | Что было открыто |
|---|---|
| [explorer-files.json](explorer-files.json) | Проводник с тремя тестовыми файлами |
| [explorer-navigation.json](explorer-navigation.json) | Тот же каталог, срез панели управления и дерева папок |
| [explorer-minimized.json](explorer-minimized.json) | Свёрнутый Проводник |
| [settings-display.json](settings-display.json) | Параметры, масштаб и разрешение дисплея |
| [settings-sidebar.json](settings-sidebar.json) | Параметры, разделы в боковой панели |
| [settings-display-foreground.json](settings-display-foreground.json) | Параметры «Дисплей» на переднем плане |
| [settings-minimized.json](settings-minimized.json) | Свёрнутые Параметры с пустым деревом |
| [chrome-example-document.json](chrome-example-document.json) | Example Domain с содержимым страницы |
| [chrome-example-toolbar.json](chrome-example-toolbar.json) | Example Domain, только панель Chrome в Control View |
| [chrome-example-raw.json](chrome-example-raw.json) | Example Domain, панель Chrome в Raw View |
| [chrome-wikipedia-document.json](chrome-wikipedia-document.json) | Статья Rust в Wikipedia, оглавление и начало статьи |
| [chrome-wikipedia-toolbar.json](chrome-wikipedia-toolbar.json) | Wikipedia, только панель Chrome в Control View |
| [chrome-wikipedia-raw.json](chrome-wikipedia-raw.json) | Wikipedia, панель Chrome в Raw View |
| [chrome-github-document.json](chrome-github-document.json) | Репозиторий Rust на GitHub, навигация и ссылки |
| [chrome-github-toolbar.json](chrome-github-toolbar.json) | GitHub, только панель Chrome в Control View |
| [chrome-github-foreground.json](chrome-github-foreground.json) | Репозиторий Rust на GitHub на переднем плане |
| [charmap-dialog.json](charmap-dialog.json) | «Таблица символов», выбор и копирование |
| [charmap-initial.json](charmap-initial.json) | То же приложение в первом проходе |

## Обезличивание

Скрипт заменяет заголовки окон, неизвестные имена, значения полей и нативные
идентификаторы. Одинаковые строки одного поля получают одинаковую замену
внутри снимка. У полей паролей значение всегда `null`. Явно проверенные
подписи перечислены в [словаре](../observation-labels.json), где имена тестовых
файлов заменены на вымышленные.

Из корня репозитория запустите, указав локальный файл из пробы и новый выходной файл:

```powershell
python fixtures/anonymize_observation.py raw.json sanitized.json
```

`--public-labels fixtures/observation-labels.json` сохраняет проверенные подписи.
`--ids` принимает список идентификаторов через пробел и включает всех предков.
[Манифест](../observation-sources.csv) задаёт входные файлы относительно локального
`spikes/uia-tree/observations/` и идентификаторы для каждого среза.
