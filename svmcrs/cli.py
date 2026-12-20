import argparse
import sys
from pathlib import Path

from svmcrs import bench


def main() -> int:
    parser = argparse.ArgumentParser(prog="svmcrs")
    sub = parser.add_subparsers(dest="command", required=True)

    bench_parser = sub.add_parser("bench")
    bench_sub = bench_parser.add_subparsers(dest="bench_command", required=True)

    list_parser = bench_sub.add_parser("list")
    list_parser.add_argument("--root", type=Path, default=bench.default_root())

    verify_parser = bench_sub.add_parser("verify")
    verify_parser.add_argument("cases", nargs="*")
    verify_parser.add_argument("--root", type=Path, default=bench.default_root())
    verify_parser.add_argument("-v", "--verbose", action="store_true")

    args = parser.parse_args()

    if args.command == "bench" and args.bench_command == "list":
        for case in bench.load_cases(args.root):
            print(f"{case.id}  {case.class_id:<7} {case.severity:<9} {case.title}")
        return 0

    if args.command == "bench" and args.bench_command == "verify":
        cases = bench.load_cases(args.root, args.cases)
        if not cases:
            print("no matching cases", file=sys.stderr)
            return 2
        results = [bench.verify_case(args.root, case, verbose=args.verbose) for case in cases]
        bench.print_summary(results)
        return 0 if all(r.valid for r in results) else 1

    return 2


if __name__ == "__main__":
    sys.exit(main())
