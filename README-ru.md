# Tester

Консольный **coding-агент** с отдельным режимом **тестов** - генерация, прогон и починка тестов или правки проекта в чате.

### Установка

```bash
curl -fsSL https://raw.githubusercontent.com/magomedcoder/tester/main/install.sh | sh
```

Windows (cmd):

```bat
curl -fsSL -o install.cmd https://raw.githubusercontent.com/magomedcoder/tester/main/install.cmd && install.cmd
```

### Быстрый старт

```bash
# Coding - интерактивный агент
tester /путь-проекту

# Тесты - plan -> generate -> run -> repair
tester test run /путь-проекту
```

Гайды (coding, тестирование, режимы, CLI/TUI, конфиг): **[docs/ru/](docs/ru/README.md)**.

[English](README.md)
