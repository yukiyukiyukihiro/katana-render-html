from __future__ import annotations
import hashlib
import subprocess
import unittest
from pathlib import Path
from unittest.mock import patch
import html_performance_harness_dependency_closure as closure
from html_performance_harness_dependency_closure import (
    verify_harness_closure,
    verify_split_harness_closure,
)

def _lock(shared_version: str = "1.0.0", sdk_version: str = "0.4.23",
          sdk_child_version: str = "1.0.0", harness_edges: str = '"serde 1.0.0"',
          serde_edges: str = '"shared 1.0.0"') -> bytes:
    packages = [
        f'''[[package]]\nname = "krr-html-performance-harness"\nversion = "0.1.0"\ndependencies = [{harness_edges}, "katana-render-runtime {sdk_version}"]''',
        f'''[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+https://example.invalid/index"\nchecksum = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"\ndependencies = [{serde_edges.replace("1.0.0", shared_version)}]''',
        f'''[[package]]\nname = "shared"\nversion = "{shared_version}"\nsource = "registry+https://example.invalid/index"\nchecksum = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"''',
        f'''[[package]]\nname = "katana-render-runtime"\nversion = "{sdk_version}"\ndependencies = ["sdk-child {sdk_child_version}"]''',
        f'''[[package]]\nname = "sdk-child"\nversion = "{sdk_child_version}"\nsource = "registry+https://example.invalid/index"\nchecksum = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"''',
    ]
    return ("version = 3\n\n" + "\n\n".join(packages) + "\n").encode()

def _utf8_iter_lock(version: str = "1.0.4") -> bytes:
    return (
        'version = 4\n\n'
        '[[package]]\nname = "krr-html-performance-harness"\nversion = "0.1.0"\n'
        f'dependencies = ["katana-render-runtime 0.4.23", "utf8_iter {version}"]\n\n'
        '[[package]]\nname = "katana-render-runtime"\nversion = "0.4.23"\n\n'
        '[[package]]\nname = "utf8_iter"\n'
        f'version = "{version}"\n'
        'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
        'checksum = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"\n'
    ).encode()

def _split_locks() -> tuple[bytes, bytes]:
    parent = _lock().replace(
        b'name = "katana-render-runtime"\nversion = "0.4.23"\n',
        b'name = "katana-render-runtime"\nversion = "0.4.23"\n'
        b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
        b'checksum = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd"\n',
        1,
    )
    current = parent.replace(
        b'dependencies = ["serde 1.0.0", "katana-render-runtime 0.4.23"]',
        b'dependencies = ["serde 1.0.0", "katana-render-runtime 0.4.23", '
        b'"katana-render-html 0.4.26", "katana-render-support 0.1.0"]',
        1,
    )
    current += (
        b'\n[[package]]\nname = "katana-render-html"\nversion = "0.4.26"\n'
        b'\n[[package]]\nname = "katana-render-support"\nversion = "0.1.0"\n'
        b'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
        b'checksum = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"\n'
    )
    parent = parent.replace(
        b'dependencies = ["serde 1.0.0", "katana-render-runtime 0.4.23"]',
        b'dependencies = ["serde 1.0.0", "katana-render-runtime 0.4.23", "katana-render-runtime 0.4.24"]',
        1,
    ) + b'\n[[package]]\nname = "katana-render-runtime"\nversion = "0.4.24"\n'
    return parent, current
