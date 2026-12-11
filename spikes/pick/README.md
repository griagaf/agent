# Проба 0.5. Выбор элемента из списка (S2-02)

Отдельная утилита на `reqwest` сравнивает две или три модели одного
OpenAI-совместимого сервиса. В [наборе](cases.tsv) десять вручную составленных
целей с десятью кандидатами каждая. Для каждой цели выполняются пять вызовов
со сдвигом списка. Модели получают одинаковые 50 запросов, порядок вызовов
чередуется. Корректный ответ содержит только число от 1 до 10.

В TSV записываются ожидаемый и полученный номера, результат проверки, полное
время до получения и разбора ответа, входные и выходные токены из поля
`usage`. Сводка показывает точность по всем попыткам, p50 и p95 методом
ближайшего ранга для полученных ответов, суммарные токены и число ответов
с известным расходом. Ошибка API входит в число попыток и снижает точность.
При полных замерах модель выбирается по точности, затем по меньшему p95,
затем по меньшему измеренному расходу токенов. Для сравнения расхода
используется статистика с покрытием всех попыток. Полное равенство
оставляет выбор открытым.

## OpenRouter на бесплатном тарифе

Бесплатные варианты ограничены общим дневным лимитом 50 вызовов и лимитом
20 вызовов в минуту. Для двух моделей нужны два дневных окна. Запуски ниже
делают по 25 вызовов на модель в каждом окне, с интервалом между стартами
не меньше 3,2 секунды. [Лимиты OpenRouter](https://openrouter.ai/docs/api/reference/limits).

Из корня репозитория в PowerShell, с ключом в переменной `PICK_API_KEY`:

```powershell
$env:PICK_API_URL = 'https://openrouter.ai/api/v1/chat/completions'
$env:PICK_INTERVAL_MS = '3200'
$pickModels = 'nvidia/nemotron-3.5-lightning:free', 'meta/muse-ember-1.1:free'
$env:PICK_TRIAL_START = '1'
$env:PICK_TRIAL_END = '25'
cargo run --manifest-path spikes/pick/Cargo.toml -- @pickModels |
    Set-Content -Encoding utf8 spikes/pick/openrouter-day1.local
```

После обновления дневной квоты выполните второй прогон с тем же адресом,
ключом, интервалом и моделями.

```powershell
$env:PICK_TRIAL_START = '26'
$env:PICK_TRIAL_END = '50'
cargo run --manifest-path spikes/pick/Cargo.toml -- @pickModels |
    Set-Content -Encoding utf8 spikes/pick/openrouter-day2.local
cargo run --manifest-path spikes/pick/Cargo.toml -- --summarize spikes/pick/openrouter-day1.local spikes/pick/openrouter-day2.local
```

Без `PICK_TRIAL_START` и `PICK_TRIAL_END` утилита выполняет все 50 сценариев
на каждую модель за один запуск.

## GPT через AIKeysForYou

Команда воспроизводит параметры повторного замера через шлюз. Утилита
отправляет `reasoning_effort: none` и `max_completion_tokens: 256`, без
явной настройки температуры. Значения описывают запрос к шлюзу.
Запуск из корня репозитория в PowerShell с ключом этого шлюза в `PICK_API_KEY`:

```powershell
$env:PICK_API_URL = 'https://api.aikeysforyou.com/v1/chat/completions'
$env:PICK_DISABLE_REASONING = '1'
$env:PICK_INTERVAL_MS = '4000'
$env:PICK_TIMEOUT_SECS = '60'
$env:PICK_TRIAL_START = '1'
$env:PICK_TRIAL_END = '50'
cargo run --manifest-path spikes/pick/Cargo.toml -- gpt-6-luna gpt-6.1-terra |
    Set-Content -Encoding utf8 spikes/pick/gpt-aikeys.local
```
