"""Выбирает поля контракта Observation и поддерево с родительскими связями."""

import json


ROLES = set("button link edit check_box radio_button combo_box list_item tree_item "
            "menu_item tab text image document window other".split())
QUALITIES = {"good", "sparse", "empty"}


def typed(value, kind):
    if type(value) is not kind:
        raise ValueError(f"ожидался тип {kind.__name__}")
    return value


def fields(source, kind, names):
    return {name: typed(source[name], kind) for name in names.split()}


def rectangle(source):
    return fields(source["rect"], int, "x y w h")


def window_fields(source):
    return {
        "rect": rectangle(source),
        **fields(source, int, "monitor"),
        **fields(source, bool, "foreground unreadable"),
    }


def element_fields(source):
    role = typed(source["role"], str)
    if role not in ROLES:
        raise ValueError("неизвестная роль")
    return {
        **fields(source, int, "id window"),
        "parent": optional(source["parent"], int),
        "role": role,
        "rect": rectangle(source),
        **fields(source, bool, "enabled offscreen focused selected password"),
        "toggled": optional(source["toggled"], bool),
    }


def optional(value, kind):
    return None if value is None else typed(value, kind)


def select_elements(elements, requested):
    parents = {typed(node["id"], int): optional(node["parent"], int) for node in elements}
    if len(parents) != len(elements):
        raise ValueError("идентификаторы элементов должны быть уникальны")
    if requested is None:
        return elements
    kept = set()
    for node in requested:
        while node is not None and node not in kept:
            kept.add(node)
            node = parents[node]
    return [element for element in elements if element["id"] in kept]


def write_observation(output, data):
    """Записывает по одной записи на строку для удобных диффов фикстур."""
    header = json.dumps(data["epoch"])
    output.write(f'{{\n  "epoch": {header},\n')
    for key in ("windows", "elements"):
        output.write(f'  "{key}": [\n')
        output.write(",\n".join(f"    {json.dumps(item, ensure_ascii=False)}" for item in data[key]))
        output.write('\n  ],\n')
    quality = json.dumps(data["quality"])
    output.write(f'  "quality": {quality}\n}}\n')
