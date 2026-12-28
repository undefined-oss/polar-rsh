"""The Outpost conformance suite: Polar's vendored scenario harness, driving
the Rust `rust_client` adapter.

Redis runs in a testcontainer for the session; `E2E_REDIS_URL` points the
suite at a server of your own instead (the harness's `local_redis` honors
it), which is how CI reuses its service container.
"""

import atexit
import os

import pytest
from testcontainers.community.redis import RedisContainer


@pytest.fixture(scope="session", autouse=True)
def redis_url() -> str | None:
    url = os.environ.get("E2E_REDIS_URL")
    if url:
        yield url
        return
    # One Redis for the whole session: scenarios keep their keys apart by a
    # UUID namespace and delete them when they end.
    container = RedisContainer("redis:8-alpine")
    container.start()
    atexit.register(container.stop)
    url = "redis://{}:{}/0".format(
        container.get_container_host_ip(), container.get_exposed_port(6379)
    )
    os.environ["E2E_REDIS_URL"] = url
    yield url
    del os.environ["E2E_REDIS_URL"]
