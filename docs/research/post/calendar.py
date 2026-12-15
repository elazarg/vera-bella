"""Calendar arrivals, in birds. Exposed records and plan in protocol.md."""
from fractions import Fraction

# Savelon via Hayhurst, "The Pigeon Post into Paris", monthly counts.
PERIODS = [
    ("Sep-Oct 1870", 105, 22),
    ("Nov 1870", 83, 19),
    ("Dec 1870", 49, 12),
    ("Jan 1871", 43, 3),
    ("Feb 1871", 22, 3),
]


def forecasts(periods):
    _, releases, arrivals = periods[0]
    previous = arrivals
    for name, sent, count in periods[1:]:
        yield name, sent, count, sent * Fraction(arrivals, releases), previous
        releases += sent
        arrivals += count
        previous = count


if __name__ == "__main__":
    rows = list(forecasts(PERIODS))
    print("Period     Released  Arrived  Pooled yield  Previous count")
    for name, sent, count, pooled, last in rows:
        print(f"{name:10} {sent:8} {count:8} {float(pooled):13.2f} {last:15}")
    for index, label in [(3, "Pooled yield"), (4, "Previous count")]:
        mae = sum(abs(row[index] - row[2]) for row in rows) / len(rows)
        print(f"{label} mean absolute error {float(mae):.3f} birds")
