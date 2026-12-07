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

| Угроза                       | Защита                           |
| ---------------------------- | -------------------------------- |
| Запись вне разрешённых путей | Adapter `path_allowed`, код `5`  |
| `..` / вне корня             | `path_escapes_root`              |
| Бесконечный repair           | Встроенный лимит repair-попыток  |
| Произвольный shell           | Whitelist argv                   |
| Docker                       | Только `run.allow_docker`        |
| Security auto-apply          | Только явный apply в `/security` |

## Локаль

`--locale` -> `HARATSAN_LOCALE` -> `LC_*`/`LANG` -> `en` -> иначе `locale` в toml.

## Пути

**Home** (`~/.haratsan/`): `haratsan.toml`, `model`, `provider`, `sessions/`, `workflows/`, `logs/tui.log`.

**Workspace** (`.haratsan/`): `session_id` (фокус UI; у параллельных вкладок свои id), `plan.json`, `audit.jsonl`, `checkpoints/`, `wiki/`, `docs/`, `traces/`, repair-файлы, `workspace/<hash>/` (кэши analysis: graph / **chunks** / embeddings, без legacy `graph.json`).

### Analysis: AST chunking

Одна нарезка исходников для слоёв индекса (не fixed-size окна и не «весь файл»):

- **Границы:** tree-sitter defs - функция / метод / класс / модуль / блок
- **Поля чанка:** `chunk_id`, file, range (строки/байты), `kind`, symbol/qualname, `parent_chunk_id`, `text_hash`, индексный `text`
- **Overlap:** только на границах (docs/attrs + несколько строк контекста); тела соседей не склеиваются
- **Fallback:** не-code / parse fail → lexical окна с `kind=fallback`
- **API:** `haratsan-analysis::chunking` (`AstChunker`, `ChunkStore`, `ensure_chunk_store`); кэш - `workspace/<hash>/chunks/`

Embeddings берут те же AST-срезы. Lexical/trigram и retrieval-пакет - поверх этого store.

## Локальные проверки CI

Из исходников, перед push/PR:

```bash
./scripts/check.sh
```

Те же шаги, что `.github/workflows/ci.yml` (`fmt`, `clippy -D warnings`, `test`). Подробнее: [Contributing](../../CONTRIBUTING.md).

Гайды: [getting-started](getting-started.md) [modes](modes.md) [coding](coding.md) [testing](testing.md) [config](config.md).
