from argparse import ArgumentParser
from importlib import import_module

parser = ArgumentParser()
parser.add_argument("day", type=int, help="day number")
parser.add_argument("filename", help="path to data filename")

args = parser.parse_args()

module = import_module(f".day_{args.day:02d}", "aoc")
with open(args.filename) as f:
    module.main(f)
