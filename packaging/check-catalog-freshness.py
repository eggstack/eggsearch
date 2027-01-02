#!/usr/bin/env python3
"""Fail when the bundled cutoff catalog has not been refreshed recently.

`catalog_as_of` is the newest day any record in the manifest claims to describe.
Past that day the answer is not merely old, it is unmarked, so a release that
carries it would publish a temporal claim nobody re-checked.
"""

import argparse
import datetime
import json
import os
import sys

MAX_AGE_DAYS = 120

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MANIFEST = os.path.join(ROOT, "src", "meta", "knowledge_delta", "catalog.json")
REFRESH = "python3 packaging/sync-knowledge-cutoffs.py"


def catalog_as_of(entries):
    dates = [entry.get("verified_at") or "" for entry in entries]
    dates += [entry.get("facts_as_of") or "" for entry in entries]
    dates = [date for date in dates if date]
    return max(dates) if dates else ""


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--today",
        help="evaluate against this date instead of the clock, so the failure path is provable",
    )
    args = parser.parse_args()
    with open(MANIFEST, encoding="utf-8") as handle:
        entries = json.load(handle)
    as_of = catalog_as_of(entries)
    if not as_of:
        print("catalog-freshness: the manifest records no catalog_as_of date")
        return 1
    try:
        recorded = datetime.date.fromisoformat(as_of)
    except ValueError:
        print("catalog-freshness: catalog_as_of is not a YYYY-MM-DD date: " + as_of)
        return 1
    today = (
        datetime.date.fromisoformat(args.today)
        if args.today
        else datetime.datetime.now(datetime.timezone.utc).date()
    )
    age = (today - recorded).days
    if age > MAX_AGE_DAYS:
        print(
            "catalog-freshness: the catalog is " + str(age) + " days old (as of "
            + as_of + ", limit " + str(MAX_AGE_DAYS) + "); refresh it with:"
        )
        print("  " + REFRESH)
        return 1
    print("catalog-freshness: catalog_as_of " + as_of + " is " + str(age) + " days old")
    return 0


if __name__ == "__main__":
    sys.exit(main())
