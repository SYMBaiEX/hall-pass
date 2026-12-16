import unittest
from graphlib import CycleError
from roadmap import schedule


def node(key, *deps):
    return dict(id=key, title=key, owner="test", detail="test", deps=list(deps), status="next")


class Roadmap(unittest.TestCase):
    def test_parallel(self):
        result = schedule([node("c","a","b"), node("b"), node("a")])
        self.assertEqual([n["wave"] for n in result], [1,1,2])
        self.assertFalse(result[-1]["ready"])

    def test_invalid(self):
        for tasks in [[node("a"),node("a")], [node("a","b")],
                      [node("a"), dict(node("b","a"),status="tested")]]:
            with self.assertRaises(ValueError):
                schedule(tasks)
        with self.assertRaises(CycleError):
            schedule([node("a","b"), node("b","a")])

if __name__ == "__main__":
    unittest.main()
