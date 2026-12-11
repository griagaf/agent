"""Создаёт обезличенное Observation из локального JSON."""

import argparse
import json
from pathlib import Path

from observation_data import (
    QUALITIES, element_fields, optional, select_elements, typed, window_fields, write_observation,
)

PUBLIC_APPS = {"explorer.exe", "applicationframehost.exe", "systemsettings.exe",
               "chrome.exe", "charmap.exe"}


class Labels:
    def __init__(self, public):
        self.public = public
        self.aliases = {}

    def alias(self, value, prefix):
        value = optional(value, str)
        if not value:
            return value
        aliases = self.aliases.setdefault(prefix, {})
        return aliases.setdefault(value, f"{prefix}{len(aliases) + 1}")

    def window(self, source):
        app = typed(source["app"], str)
        return {
            "title": self.alias(source["title"], "Окно "),
            "app": app if app.lower() in PUBLIC_APPS else self.alias(app, "Программа "),
            **window_fields(source),
        }

    def element(self, source):
        fields = element_fields(source)
        name = typed(source["name"], str)
        return {
            **fields,
            "name": self.public[name] if name in self.public and not fields["password"]
            else self.alias(name, "Элемент "),
            "stable_id": self.alias(source["stable_id"], "id-"),
            "native_kind": self.alias(source["native_kind"], "class-"),
            "value": None if fields["password"] else self.alias(source["value"], "Значение "),
        }


def anonymize(source, public=None, ids=None):
    labels = Labels(public or {})
    quality = typed(source["quality"], str)
    if quality not in QUALITIES:
        raise ValueError("неизвестное качество дерева")
    return {
        "epoch": typed(source["epoch"], int),
        "windows": [labels.window(window) for window in source["windows"]],
        "elements": [labels.element(element) for element in select_elements(source["elements"], ids)],
        "quality": quality,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--public-labels", type=Path, help="явно проверенные замены имён")
    parser.add_argument("--ids", type=int, nargs="+", help="элементы для сохранения вместе с предками")
    args = parser.parse_args()
    try:
        source = json.loads(args.source.read_text(encoding="utf-8-sig"))
        public = json.loads(args.public_labels.read_text(encoding="utf-8")) if args.public_labels else {}
        public = {typed(name, str): typed(label, str) for name, label in typed(public, dict).items()}
        sanitized = anonymize(source, public, args.ids)
        with args.output.open("x", encoding="utf-8", newline="\n") as output:
            write_observation(output, sanitized)
    except (OSError, KeyError, TypeError, ValueError):
        parser.exit(1, "Ошибка чтения формата Observation или создания нового файла.\n")


if __name__ == "__main__":
    main()
