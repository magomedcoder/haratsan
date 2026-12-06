# Справка

## Коды выхода

| Код | Смысл                                                                                                            |
| --- | ---------------------------------------------------------------------------------------------------------------- |
| `0` | Успех                                                                                                            |
| `1` | Общая ошибка                                                                                                     |
| `2` | Нет целей в плане (`NO_GOALS`); security fail-on - CI-gate helper / текст в TUI, не типичный exit из `/security` |
| `3` | Модель / LLM недоступна                                                                                          |
| `4` | Тест не починен за budget repair                                                                                 |
| `5` | Path / write policy / нужно подтверждение update                                                                 |

## Угрозы и защиты

| Угроза                       | Защита                           |
| ---------------------------- | -------------------------------- |
| Запись вне разрешённых путей | Adapter `path_allowed`, код `5`  |
| `..` / вне корня             | `path_escapes_root`              |
| Бесконечный repair           | `run.repair_attempts`            |
| Произвольный shell           | Whitelist argv                   |
| Docker                       | Только `run.allow_docker`        |
| Security auto-apply          | Только явный apply в `/security` |

## Локаль

`--locale` -> `HARATSAN_LOCALE` -> `LC_*`/`LANG` -> `en` -> иначе `locale` в toml.

## Пути

**Home** (`~/.haratsan/`): `haratsan.toml`, `model`, `provider`, `sessions/`, `workflows/`, `logs/tui.log`.

**Workspace** (`.haratsan/`): `session_id`, `plan.json`, `audit.jsonl`, `checkpoints/`, `wiki/`, `docs/`, `traces/`, repair-файлы.

## Локальные проверки CI

Из исходников, перед push/PR:

```bash
./scripts/check.sh
```

Те же шаги, что `.github/workflows/ci.yml` (`fmt`, `clippy -D warnings`, `test`). Подробнее: [Contributing](../../CONTRIBUTING.md).

Гайды: [getting-started](getting-started.md) [modes](modes.md) [coding](coding.md) [testing](testing.md) [config](config.md).
