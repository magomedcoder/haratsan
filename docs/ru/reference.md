# Справка

## Коды выхода

| Код | Смысл                                                                                                            |
| --- | ---------------------------------------------------------------------------------------------------------------- |
| `0` | Успех                                                                                                            |
| `1` | Общая ошибка                                                                                                     |
| `2` | Нет целей в плане (`NO_GOALS`); security fail-on - CI-gate helper / текст в TUI, не типичный exit из `/security` |
| `3` | Модель / LLM недоступна                                                                                          |
| `5` | Path / write policy                                                                                              |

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

Порядок: `--locale` -> `LC_*`/`LANG` -> default `en` -> иначе `locale` в toml, если не forced.

## Важные пути

### Home (`~/.haratsan/`)

| Путь                          | Роль                                             |
| ----------------------------- | ------------------------------------------------ |
| `haratsan.toml`               | Конфиг                                           |
| `model` / `provider`          | Активные id                                      |
| `haratsan.db`                 | Чаты, recents, permissions, audit, pipeline, SSH |
| `daemon.json` / `daemon.sock` | Адрес фонового daemon                            |
| `workflows/`                  | Workflow-файлы                                   |
| `logs/tui.log`                | Ошибки TUI                                       |
| `logs/daemon.log`             | Лог daemon                                       |
| `projects/<hash>/`            | Кэш проекта                                      |
| `stt/`                        | Модели STT                                       |

### Кэш проекта (`~/.haratsan/projects/<hash>/`)

| Путь                 | Роль                                                                     |
| -------------------- | ------------------------------------------------------------------------ |
| `checkpoints/`       | Blob'ы файлов для rewind                                                 |
| `wiki/`, `docs/`     | Кэши wiki / документов                                                   |
| `traces/`            | Validation traces                                                        |
| `workspace/`         | Analysis-кэши: `merkle/`, `chunks/`, `lexical/`, `graph/`, `embeddings/` |
| `workspace/chunks/`  | AST chunk store (`chunks.jsonl` + `meta.json`)                           |
| `workspace/merkle/`  | Merkle leaf map + root для инкрементального sync                         |
| `workspace/lexical/` | Sparse n-gram posting index                                              |
| `summaries.json`     | Template module architecture cards                                       |

### Workspace (`.haratsan/`)

| Путь                                                                | Роль                                           |
| ------------------------------------------------------------------- | ---------------------------------------------- |
| `MEMORY.md`, `skills/`, `knowledge/`, `agents/`, `tasks/`, `hooks/` | Файлы проекта после `/init` и локальные skills |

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
./check.sh
```

Тот же тестовый gate, что `.github/workflows/check.yml` (`fmt`, `clippy -D warnings`, `test`, `--locked`). На Linux gnu для сборки нужны `pkg-config` и `libasound2-dev`. На `main` `check.yml` затем вызывает `.github/workflows/build.yml`: `cargo build --release` для всех release-целей и проверка, что каждый бинарник лежит в `target/<triple>/release/`. Тег `v*` запускает `.github/workflows/release.yml`, который вызывает тот же `build.yml` и публикует ассеты GitHub Release. Подробнее: [Contributing](../../CONTRIBUTING.md).

## Связанные гайды

[README](../../README-ru.md) [Агент](agent.md) [Конфиг](config.md)
