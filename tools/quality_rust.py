"""Rust AST inventory, Lizard coverage, and narrow expression review."""

from collections import Counter
import hashlib

import lizard
from tree_sitter import Language, Parser
import tree_sitter_rust


CONTROL_NODES = {
    "if_expression",
    "match_expression",
    "for_expression",
    "while_expression",
    "loop_expression",
}
PARAMETER_NODES = {"parameter", "self_parameter", "variadic_parameter"}
COMMENT_NODES = {"line_comment", "block_comment"}


def walk(node):
    yield node
    for child in node.children:
        yield from walk(child)


def attribute_is_test(node):
    previous = node.prev_named_sibling
    while previous and previous.type in COMMENT_NODES | {"attribute_item"}:
        if previous.type in COMMENT_NODES:
            previous = previous.prev_named_sibling
            continue
        attribute = next(iter(previous.named_children), None)
        if attribute:
            parts = attribute.named_children
            if parts and parts[0].text == b"test":
                return True
            if parts and parts[0].text == b"cfg":
                arguments = attribute.child_by_field_name("arguments")
                if arguments and [part.text for part in arguments.named_children] == [b"test"]:
                    return True
        previous = previous.prev_named_sibling
    return False


def scope(path, node):
    if path.startswith("tests/"):
        return "integration_test"
    test = False
    ancestor = node
    while ancestor:
        test = test or attribute_is_test(ancestor)
        ancestor = ancestor.parent
    base = (
        "library"
        if path.startswith("src/")
        else "example"
        if path.startswith("examples/")
        else "support"
    )
    return f"{base}_test" if test else base


def qualified_name(node):
    name = node.child_by_field_name("name")
    parts = [name.text.decode() if name else f"<closure@{node.start_point.row + 1}>"]
    ancestor = node.parent
    while ancestor:
        if ancestor.type in {"impl_item", "trait_item", "mod_item", "function_item"}:
            label = ancestor.child_by_field_name("type" if ancestor.type == "impl_item" else "name")
            if label:
                parts.append(label.text.decode())
        ancestor = ancestor.parent
    return "::".join(reversed(parts))


def parameter_count(node):
    parameters = node.child_by_field_name("parameters")
    if not parameters:
        return 0
    if node.type == "closure_expression":
        return sum(
            child.type not in COMMENT_NODES | {"attribute_item"}
            for child in parameters.named_children
        )
    return sum(child.type in PARAMETER_NODES for child in parameters.named_children)


def control_nesting(node, depth=0):
    # Named nested functions and closures receive separate AST rows.
    if node.type in {"function_item", "closure_expression"}:
        return depth
    control = node.type in CONTROL_NODES
    if node.type == "let_declaration" and node.child_by_field_name("alternative"):
        control = True
    # An else-if chain stays at its enclosing if's level.
    chain = node.type == "if_expression" and node.parent and node.parent.type == "else_clause"
    depth += int(control and not chain)
    return max([depth, *(control_nesting(child, depth) for child in node.named_children)])


def boolean_operator(node):
    if node.type != "binary_expression":
        return None
    operator = node.child_by_field_name("operator")
    return operator.text.decode() if operator and operator.text in {b"&&", b"||"} else None


def mixed_boolean_candidates(path, root):
    candidates = []
    for node in walk(root):
        operator = boolean_operator(node)
        if not operator:
            continue
        for child in node.named_children:
            other = boolean_operator(child)
            if other and other != operator:
                candidates.append(
                    {
                        "file": path,
                        "line": node.start_point.row + 1,
                        "column": node.start_point.column + 1,
                        "end_line": node.end_point.row + 1,
                        "pattern": "mixed_unparenthesized_logical_operators",
                        "expression": node.text.decode(),
                        "status": "review candidate; not a proven defect or empirical Rust atom",
                    }
                )
                break
    return candidates


def ast_inventory(path, content):
    parser = Parser(Language(tree_sitter_rust.language()))
    root = parser.parse(content).root_node
    errors = [node for node in walk(root) if node.type == "ERROR" or node.is_missing]
    if errors:
        details = ", ".join(
            f"{node.type}@{node.start_point.row + 1}:{node.start_point.column + 1}"
            for node in errors
        )
        raise ValueError(f"Rust syntax coverage failed in {path}: {details}")
    bodies, signatures = [], []
    for node in walk(root):
        if node.type == "function_signature_item":
            signatures.append(node)
        elif node.type in {"function_item", "closure_expression"}:
            bodies.append(node)
    return bodies, signatures, mixed_boolean_candidates(path, root)


def base_row(path, content, node):
    body = node.child_by_field_name("body")
    return {
        "file": path,
        "scope": scope(path, node),
        "kind": "closure" if node.type == "closure_expression" else "function",
        "function": qualified_name(node),
        "start_line": node.start_point.row + 1,
        "end_line": node.end_point.row + 1,
        "physical_span": node.end_point.row - node.start_point.row + 1,
        "ast_parameters": parameter_count(node),
        "ast_control_nesting": control_nesting(body),
        "lizard_nloc": None,
        "lizard_ccn": None,
        "lizard_tokens": None,
        "lizard_cognitive_estimate": None,
        "lizard_parameters": None,
        "metric_domain": "AST only; Lizard metrics included in enclosing named function"
        if node.type == "closure_expression"
        else "Named function; Lizard includes closure content",
        "source_sha256": hashlib.sha256(content).hexdigest(),
    }


def is_trait_signature(node):
    parent = node.parent
    return (
        parent is not None
        and parent.type == "declaration_list"
        and parent.parent is not None
        and parent.parent.type == "trait_item"
    )


def match_metrics(path, bodies, signatures, measurements):
    measured = list(measurements)
    matched, rows, ignored = set(), [], []
    for node in bodies:
        if node.type == "closure_expression":
            continue
        name = node.child_by_field_name("name").text.decode()
        key = (name, node.start_point.row + 1, node.end_point.row + 1)
        candidates = [
            index
            for index, entry in enumerate(measured)
            if (entry.name, entry.start_line, entry.end_line) == key
        ]
        if len(candidates) != 1 or candidates[0] in matched:
            raise ValueError(f"Lizard coverage failed in {path}: {key}, matches={len(candidates)}")
        index = candidates[0]
        matched.add(index)
        rows.append((node, measured[index]))
    for index, entry in enumerate(measured):
        if index in matched:
            continue
        declarations = [
            node
            for node in signatures
            if is_trait_signature(node)
            and node.child_by_field_name("name").text.decode() == entry.name
            and node.start_point.row + 1 == entry.start_line
        ]
        if not declarations:
            raise ValueError(
                f"Unexpected Lizard function in {path}: {entry.name}@{entry.start_line}"
            )
        if len(declarations) != 1:
            raise ValueError(f"Unexpected Lizard row in {path}: {entry.name}@{entry.start_line}")
        ignored.append(
            {
                "file": path,
                "function": entry.name,
                "line": entry.start_line,
                "reason": "AST bodyless trait signature; no body metrics reported",
            }
        )
    return rows, ignored


def analyze(path, content):
    bodies, signatures, candidates = ast_inventory(path, content)
    analyzer = lizard.FileAnalyzer(lizard.get_extensions(["cognitive"]))
    measurements = analyzer.analyze_source_code(path, content.decode("utf-8")).function_list
    measured, ignored = match_metrics(path, bodies, signatures, measurements)
    rows = [base_row(path, content, node) for node in bodies if node.type == "closure_expression"]
    for node, entry in measured:
        row = base_row(path, content, node)
        row.update(
            {
                "lizard_nloc": entry.nloc,
                "lizard_ccn": entry.cyclomatic_complexity,
                "lizard_tokens": entry.token_count,
                "lizard_cognitive_estimate": entry.cognitive_complexity,
                "lizard_parameters": entry.parameter_count,
            }
        )
        rows.append(row)
    coverage = {
        "named_functions": len(measured),
        "closures": len(rows) - len(measured),
        "bodyless_signatures": len(signatures),
        "ignored_lizard_trait_rows": ignored,
    }
    return rows, candidates, coverage


def summarize(rows):
    scopes = Counter(row["scope"] for row in rows if row["kind"] == "function")
    named = [row for row in rows if row["kind"] == "function"]
    return {
        "named_functions_by_scope": dict(scopes),
        "named_functions": len(named),
        "closures": len(rows) - len(named),
        "maximum_cognitive_estimate": max(
            (row["lizard_cognitive_estimate"] for row in named), default=None
        ),
    }
