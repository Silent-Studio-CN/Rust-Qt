"""Generate the documentation-site version for every build.

The version format is:  vQ6-11.12-YY.MM.DD-UTC+8-HH.MM.SS
The clipboard format is: 61112.YYMMDD.<unix-seconds>

The CI workflow sets DOC_VERSION and DOC_VERSION_TS once so both the Chinese
and English builds share exactly the same stamp. Local builds fall back to the
current UTC+8 time.
"""
import datetime
import os
import time


def _stamp():
    version = os.environ.get("DOC_VERSION")
    epoch = os.environ.get("DOC_VERSION_TS") or str(int(time.time()))
    if not version:
        now = datetime.datetime.now(datetime.timezone.utc) + datetime.timedelta(hours=8)
        version = f"vQ6-11.12-{now:%y.%m.%d}-UTC+8-{now:%H.%M.%S}"
    parts = version.split("-")
    date_part = parts[2].replace(".", "") if len(parts) > 2 else ""
    return version, f"61112.{date_part}.{epoch}"


def on_config(config):
    version, compact = _stamp()
    config.extra["doc_version"] = version
    config.extra["doc_version_copy"] = compact
    return config
