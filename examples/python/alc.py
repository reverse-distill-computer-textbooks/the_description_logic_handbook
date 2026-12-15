"""Evaluate ALC terms in a supplied finite interpretation; not a satisfiability solver."""
import sys


def extension(term, size, atoms, roles):
    op, *args = term
    if op == "atom":
        return set(atoms.get(args[0], ()))
    universe = set(range(size))
    if op == "not":
        return universe - extension(args[0], size, atoms, roles)
    if op in ("and", "or"):
        left, right = (extension(t, size, atoms, roles) for t in args)
        return left & right if op == "and" else left | right
    if op not in ("some", "all"):
        raise ValueError(op)
    role, child = args
    target = extension(child, size, atoms, roles)
    edges = roles.get(role, ())
    if op == "some":
        return {x for x, y in edges if y in target}
    return universe - {x for x, y in edges if y not in target}


def check():
    edges = [(i, j) for i in range(3) for j in range(3)]
    a = ("atom", "A")
    for mask in range(512):
        roles = {"r": [edge for i, edge in enumerate(edges) if mask >> i & 1]}
        for av in range(8):
            atoms = {"A": {i for i in range(3) if av >> i & 1}}
            def ext(t):
                return extension(t, 3, atoms, roles)
            universal = ("all", "r", a)
            dual = ("not", ("some", "r", ("not", a)))
            assert ext(universal) == ext(dual)
            assert ext(("or", a, ("not", a))) == {0, 1, 2}
            assert not ext(("and", a, ("not", a)))
            for x in range(3):
                successors = [y for src, y in roles["r"] if src == x]
                assert (x in ext(universal)) == all(y in atoms["A"] for y in successors)
                assert (x in ext(("some", "r", a))) == any(y in atoms["A"] for y in successors)


if __name__ == "__main__":
    if "--test" in sys.argv:
        check()
        print("4096 ALC interpretations checked")
    else:
        atoms = {"A": {1}}
        roles = {"r": [(0, 1), (0, 2)]}
        for op in ("some", "all"):
            print(f"{op} r.A = {sorted(extension((op, 'r', ('atom', 'A')), 3, atoms, roles))}")
