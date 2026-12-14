# Справка

## Коды выхода

| Код | Смысл                                                                                                            |
| --- | ---------------------------------------------------------------------------------------------------------------- |
| `0` | Успех                                                                                                            |
| `1` | Общая ошибка                                                                                                     |
| `2` | Нет целей в плане (`NO_GOALS`); security fail-on - CI-gate helper / текст в TUI, не типичный exit из `/security` |
| `3` | Модель / LLM недоступна                                                                                          |
| `5` | Path / write policy / нужно подтверждение update                                                                 |

## Угрозы и защиты

| Угроза                       | Защита                                                |
| ---------------------------- | ----------------------------------------------------- |
| Запись вне разрешённых путей | Adapter `path_allowed` + exit `5`                     |
| Путь с `..` / вне корня      | `path_escapes_root`                                   |
| Бесконечный repair           | Встроенный лимит repair-попыток                       |
| Произвольный shell           | Whitelist argv tools (+ опциональный UI start script) |
| Docker                       | Выкл., пока нет `run.allow_docker`                    |
| Security auto-apply          | Только явный apply в `/security`                      |

## Локаль

Порядок: `--locale` -> `HARATSAN_LOCALE` -> `LC_*`/`LANG` -> default `en` -> иначе `locale` в toml, если не forced.

## Важные пути

### Home (`~/.haratsan/` или `$HARATSAN_HOME`)

| Путь                 | Роль           |
| -------------------- | -------------- |
| `haratsan.toml`      | Конфиг         |
| `model` / `provider` | Активные id    |
| `sessions/<id>/`     | Named-чаты     |
| `workflows/`         | Workflow-файлы |
| `logs/tui.log`       | Лог TUI        |

### Workspace (`.haratsan/`)

| Путь                        | Роль                                                                      |
| --------------------------- | ------------------------------------------------------------------------- |
| `session_id`                | Указатель на активную сессию (фокус UI; параллельные вкладки хранят свои) |
| `plan.json`                 | План тестов                                                               |
| `audit.jsonl`               | Audit tools / security                                                    |
| `checkpoints/`              | Rewind                                                                    |
| `wiki/`, `docs/`            | Кэши wiki / документов                                                    |
| `traces/`, `*repair*`       | Артефакты pipeline                                                        |
| `workspace/<hash>/`         | Analysis-кэши: `merkle/`, `chunks/`, `lexical/`, `graph/`, `embeddings/`  |
| `workspace/<hash>/chunks/`  | AST chunk store (`chunks.jsonl` + `meta.json`)                            |
| `workspace/<hash>/merkle/`  | Merkle leaf map + root для инкрементального sync                          |
| `workspace/<hash>/lexical/` | Sparse n-gram posting index                                               |
| `.haratsan/summaries.json`  | Template module architecture cards                                        |

## Analysis: index stack

`IndexService` (`ensure` / `status` / `rebuild` / `touch` / `search`):

1. **AST chunking** - tree-sitter defs; boundary overlap; окна `fallback`
2. **Merkle** - hash содержимого файлов; diff -> только stale-пути
3. **Lexical / sparse n-grams** - anchors + selective grams; `lexical_search`
4. **Semantic** - embeddings на AST-чанках (opt-in); hybrid = lexical ∪ semantic
5. **Retrieval** - `prepare_edit_context` (outline + graph neighborhood + tests, с budget)
6. **Summaries** - template module cards; `explore_project` для task maps

`/index status|rebuild` и post-write `touch` идут через этот сервис.

## Локальные проверки CI

Из исходников, перед push/PR:

```bash
./scripts/check.sh
```

Те же шаги, что `.github/workflows/ci.yml` (`fmt`, `clippy -D warnings`, `test`). Подробнее: [Contributing](../../CONTRIBUTING.md).

## Связанные гайды

[Быстрый старт](getting-started.md) [Режимы](modes.md) [Coding](coding.md) [Тестирование](testing.md) [Конфиг](config.md)
