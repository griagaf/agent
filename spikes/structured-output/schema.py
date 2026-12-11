def obj(**properties):
    return {
        "type": "object",
        "properties": properties,
        "required": list(properties),
        "additionalProperties": False,
    }


def array(items):
    return {"type": "array", "items": items}


STRING = {"type": "string"}
INTEGER = {"type": "integer"}
REF = {"$ref": "#/$defs/condition"}
KINDS = ("all", "any", "visible")
TREE = obj(steps=array(obj(title=STRING, success=REF)))
TREE["$defs"] = {
    "condition": {"anyOf": [
        obj(type={"const": kind}, of=array(REF)) for kind in KINDS[:2]
    ] + [obj(type={"const": "visible"}, name=STRING)]}
}
FLAT = obj(steps=array(obj(title=STRING, root=INTEGER, nodes=array(obj(
    id=INTEGER, kind={"enum": list(KINDS), "type": "string"},
    children=array(INTEGER), name=STRING,
)))))


def normalize_tree(node):
    if not isinstance(node, dict):
        raise ValueError("invalid condition")
    kind = node.get("type")
    if kind == "visible" and set(node) == {"type", "name"} and isinstance(node["name"], str):
        return kind, node["name"]
    if kind in KINDS[:2] and set(node) == {"type", "of"} and isinstance(node["of"], list):
        return kind, tuple(sorted(map(normalize_tree, node["of"])))
    raise ValueError("invalid condition")


def normalize_flat(step):
    if not isinstance(step["nodes"], list) or type(step["root"]) is not int:
        raise ValueError("invalid graph")
    nodes = {}
    for node in step["nodes"]:
        if (not isinstance(node, dict) or set(node) != {"id", "kind", "children", "name"}
                or type(node["id"]) is not int or node["id"] in nodes
                or not isinstance(node["name"], str) or not isinstance(node["children"], list)
                or any(type(child) is not int for child in node["children"])):
            raise ValueError("invalid node")
        nodes[node["id"]] = node
    seen = set()

    def visit(node_id):
        if node_id in seen or node_id not in nodes:
            raise ValueError("cycle, shared or missing node")
        seen.add(node_id)
        node = nodes[node_id]
        kind = node["kind"]
        if kind == "visible" and not node["children"]:
            return kind, node["name"]
        if kind in KINDS[:2] and not node["name"]:
            return kind, tuple(sorted(map(visit, node["children"])))
        raise ValueError("invalid node kind")

    tree = visit(step["root"])
    if seen != nodes.keys():
        raise ValueError("unreachable node")
    return tree


def matches(step, expected, flat):
    fields = {"title", "root", "nodes"} if flat else {"title", "success"}
    if (not isinstance(step, dict) or set(step) != fields
            or not isinstance(step["title"], str) or not step["title"].strip()):
        return False
    try:
        tree = normalize_flat(step) if flat else normalize_tree(step["success"])
        return tree == expected
    except (ValueError, RecursionError):
        return False
