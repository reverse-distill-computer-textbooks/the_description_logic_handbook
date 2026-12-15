"""FL0: conjunction and universal restrictions, with no terminology axioms."""
import sys


def atom(name):
    return ("atom", name)


def conj(*terms):
    return ("and", terms)


def only(role, term):
    return ("all", (role, term))


def normal(form, path=()):
    """Collect (ordered role path, atom) obligations. Empty conjunction is top."""
    kind, arg = form
    if kind == "atom":
        return {(path, arg)}
    if kind == "and":
        return {pair for term in arg for pair in normal(term, path)}
    role, term = arg
    return normal(term, path + (role,))


def holds(form, node, labels, edges):
    """Independent recursive relational semantics, not the normal-form test."""
    kind, arg = form
    if kind == "atom":
        return arg in labels[node]
    if kind == "and":
        return all(holds(t, node, labels, edges) for t in arg)
    role, term = arg
    return all(holds(term, dst, labels, edges)
               for src, r, dst in edges if src == node and r == role)


def countermodel(left, right):
    a, b = normal(left), normal(right)
    missing = sorted(b - a)
    if not missing:
        return None
    path, omitted = missing[0]
    atoms = {name for _, name in a | b}
    labels = [atoms.copy() for _ in range(len(path) + 1)]
    labels[-1].remove(omitted)
    edges = [(i, role, i + 1) for i, role in enumerate(path)]
    return labels, edges


def check():
    obligations = [atom("A"), atom("B"), only("r", atom("A")),
                   only("s", atom("B")), only("r", only("s", atom("A"))),
                   only("s", only("r", atom("A")))]
    forms = [conj(*(t for i, t in enumerate(obligations) if mask >> i & 1))
             for mask in range(64)]
    negative = 0
    for left in forms:
        for right in forms:
            model = countermodel(left, right)
            if model is not None:
                negative += 1
                assert holds(left, 0, *model)
                assert not holds(right, 0, *model)
    assert negative == 3367
    assert holds(obligations[2], 0, [set()], [])
    assert countermodel(obligations[4], obligations[5]) is not None
    assert normal(only("r", conj(atom("A"), atom("B")))) == normal(
        conj(only("r", atom("A")), only("r", atom("B"))))


if __name__ == "__main__":
    if "--test" in sys.argv:
        check()
        print("4096 FL0 pairs; 3367 countermodels verified")
    else:
        left = only("r", only("s", atom("A")))
        right = only("s", only("r", atom("A")))
        model = countermodel(left, right)
        print("Neither r.s.A nor s.r.A entails the other")
        print(f"Countermodel domain size: {len(model[0])}")
        print("Universal restriction on empty relation: true")
