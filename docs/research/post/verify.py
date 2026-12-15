"""Reconstruct the offline game from its bird register. Read rb pigeon-post --json on stdin."""
import json
import sys


def check(condition, book):
    birds, plans = condition["birds"], condition["plans"]
    assert len(birds) == 61 and len(plans) == 256
    for day, count in enumerate([15, 15, 15, 16]):
        wave = birds[15 * day:15 * day + count]
        for i, (bird, sent, landed, logged, bags) in enumerate(wave):
            assert bird == 15 * day + i + 1 and sent == day * 1440 + 480 + 2 * i
            assert landed is None or 120 <= landed - sent <= 300 or 1560 <= landed - sent <= 1740
            assert (landed is None) == (logged is None)
            assert len(bags) == 4
        for choice in range(4):
            bags = [b[4][choice] for b in wave]
            assert [bags.count(i) for i in range(3)] == book["copies"][day][choice]
    arrivals = sorted((b for b in birds if b[2] is not None), key=lambda b: (b[2], b[0]))
    keeper = 0
    for _, _, landed, logged, _ in arrivals:
        keeper = max(landed, keeper) + 6
        assert logged == keeper
    for index, row in enumerate(plans):
        first = {}
        for bird, sent, _, logged, bags in arrivals:
            choice = (index >> (2 * (sent // 1440))) & 3
            first.setdefault(bags[choice], (bird, logged))
        desk = postman = 0
        deliveries = [None] * 3
        for bundle, (bird, logged) in first.items():
            begin = max(logged, desk)
            desk = begin + 45
            leave = max(desk, postman)
            deliveries[bundle] = [bird, logged, begin, desk, leave, leave + 30]
            postman = leave + 60
        for day in range(4):
            mask = sum(1 << i for i, (_, t) in first.items() if t <= day * 1440 + 1080)
            prefix = index % (4 ** (day + 1))
            assert row[0][day] == mask == plans[prefix][0][day]
        assert row[2:] == deliveries
        assert row[1] == sum(item is not None and item[-1] <= due
                             for item, due in zip(deliveries, book["deadlines"]))


def verify(book):
    assert book["schema"] == 1 and len(book["shifts"]) == 4
    assert book["deadlines"] == [2280, 3720, 5160] and book["end"] == 5400
    for shift in book["shifts"]:
        conditions = shift["conditions"]
        assert [c["name"] for c in conditions] == ["Ordinary", "Squalls", "Winter"]
        for condition in conditions:
            check(condition, book)


if __name__ == "__main__":
    if not __debug__:
        sys.exit("Run with Python assertions enabled")
    data = json.load(sys.stdin)
    verify(data)
    print("Verified 3,072 plans for build", data["build"])
