
import csv
import json
from time import sleep
from urllib import request


API_URL = "https://crates.io/api/v1/crates"
OUTPUT_FILE = "data/top_crates.csv"

PER_PAGE = 100
PAGES = 10

USER_AGENT = (
    "CratePulse/1.0 "
    "(https://github.com/davidedelpapa/CratePulse)"
)

FIELDS = [
    "name",
    "description",
    "downloads",
    "recent_downloads",
    "version",
    "created",
    "updated",
    "repository",
]


def clean_description(value):
    return " ".join((value or "").split())


def fetch_page(page):
    url = f"{API_URL}?sort=downloads&per_page={PER_PAGE}&page={page}"
    req = request.Request(
        url,
        headers={
            "User-Agent": USER_AGENT,
            "Accept": "application/json",
        },
    )

    with request.urlopen(req) as response:
        data = json.loads(response.read().decode("utf-8"))

    return data["crates"]


def crate_to_row(crate):
    return {
        "name": crate.get("name", ""),
        "description": clean_description(crate.get("description")),
        "downloads": crate.get("downloads", 0),
        "recent_downloads": crate.get("recent_downloads", 0),
        "version": crate.get("max_stable_version") or "",
        "created": (crate.get("created_at") or "")[:10],
        "updated": (crate.get("updated_at") or "")[:10],
        "repository": crate.get("repository") or "",
    }


def main():
    total_crates = 0

    with open(OUTPUT_FILE, "w", newline="", encoding="utf-8") as csvfile:
        writer = csv.DictWriter(
            csvfile,
            fieldnames=FIELDS,
            quoting=csv.QUOTE_ALL
        )
        writer.writeheader()

        for page in range(1, PAGES + 1):
            print(f"Fetching page {page}/{PAGES}")
            crates = fetch_page(page)
            for crate in crates:
                writer.writerow(crate_to_row(crate))
                total_crates += 1
            # Respect crates.io rate limits.
            if page < PAGES:
                sleep(1)

    print(f"Exported {total_crates} crates to {OUTPUT_FILE}.")


if __name__ == "__main__":
    main()
