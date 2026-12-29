from __future__ import annotations

import json
import os
import shutil
from pathlib import Path
from unittest.mock import patch

import verify_html_performance_evidence as gate
from html_measurement_fixture_guard import GuardFixture
from html_verify_capacity import validate_guarded_build_argv
from initialize_ci_capacity_state import write_html_performance_binding
from cargo_capacity_guard_initialization import initialize


class ProtectedRegistryTest(GuardFixture):
    def test_managed_binding_covers_build_and_retained_reports(self) -> None:
        policy = Path("scripts/build/capacity-reference.json")
        shutil.copyfile(Path(__file__).resolve().parents[2] / policy, self.root / policy)
        initialize(str(self.root), repository_reference=True)
        report = self.root / "tmp/html-interaction-suite/krr.json"
        report.parent.mkdir()
        report.write_text("{}")
        retained = self.root / "ref-0"
        self.environment["CARGO_CAPACITY_PROTECTED_REFS"] = json.dumps([str(retained), str(report)])
        with patch.dict(os.environ, self.environment):
            digest = write_html_performance_binding(str(self.root), report)
        self.document = self.root / "tmp/html-performance-capacity/binding.json"
        self.assertEqual(gate.sha256(self.document), digest)
        binding = self.binding()
        self.invoke()
        (build,) = (argv for argv in self.commands if "--message-format=json" in argv)
        validate_guarded_build_argv(build, self.root, self.harness, self.cargo, "baseline",
                                    binding.state, binding.state_sha256, binding.references)
        self.assertEqual(binding.references, (str(report), str(retained)))

    def test_current_registry_accepts_pinned_positive_counts_and_rejects_invalid_identities(self) -> None:
        additional_references = [self.extra_reference]
        for index in range(41, 44):
            path = self.root / f"ref-{index}"
            path.write_bytes(str(index).encode())
            info = path.stat()
            additional_references.append({"path": str(path), "sha256": gate.sha256(path),
                                          "size": info.st_size, "dev": info.st_dev,
                                          "ino": info.st_ino, "mode": info.st_mode})
        for label, references in (
            ("one bound reference", self.references[:1]),
            ("40 references", self.references),
            ("41 references", [*self.references, additional_references[0]]),
            ("44 references", [*self.references, *additional_references]),
        ):
            with self.subTest(case=label):
                self.write_registry(references)
                self.rebind()
                binding = self.binding()
                self.assertEqual(len(binding.references), len(references))
        self.write_registry(self.references)
        self.rebind()
        cases: list[tuple[str, list[dict[str, object]], int | None, str]] = [
            ("missing references", [], None, "krr-protected-refs-successor-v1"),
            ("wrong count", self.references, 39, "krr-protected-refs-successor-v1"),
            ("wrong schema", self.references, 40, "krr-protected-refs-other-v1"),
            ("duplicate path and inode", [*self.references[:-1], self.references[0]], 40,
             "krr-protected-refs-successor-v1"),
            ("extra row field", [{**self.references[0], "unexpected": True}, *self.references[1:]], 40,
             "krr-protected-refs-successor-v1"),
            ("replaced inode", [{**self.references[0], "ino": gate._integer(self.references[0]["ino"], "ino") + 1},
                                *self.references[1:]], 40, "krr-protected-refs-successor-v1"),
            ("wrong device", [{**self.references[0], "dev": gate._integer(self.references[0]["dev"], "dev") + 1},
                              *self.references[1:]], 40, "krr-protected-refs-successor-v1"),
            ("wrong mode", [{**self.references[0], "mode": gate._integer(self.references[0]["mode"], "mode") ^ 0o100},
                            *self.references[1:]], 40, "krr-protected-refs-successor-v1"),
            ("noncanonical path", [{**self.references[0], "path": str(self.root) + "/./ref-0"},
                                   *self.references[1:]], 40, "krr-protected-refs-successor-v1"),
        ]
        for label, references, count, schema in cases:
            self.write_registry(references, physical_count=count, schema=schema)
            self.rebind()
            with self.subTest(case=label), self.assertRaises((ValueError, RuntimeError)):
                self.binding()

        symlink = self.root / "ref-symlink"
        symlink.symlink_to(self.root / "ref-0")
        symlink_record = {**self.references[0], "path": str(symlink)}
        self.write_registry([symlink_record, *self.references[1:]])
        self.rebind()
        with self.assertRaises((ValueError, RuntimeError)):
            self.binding()

        hardlink = self.root / "ref-hardlink"
        os.link(self.root / "ref-0", hardlink)
        hardlink_info = hardlink.stat()
        hardlink_record = {**self.references[0], "path": str(hardlink),
                           "dev": hardlink_info.st_dev, "ino": hardlink_info.st_ino,
                           "mode": hardlink_info.st_mode}
        self.write_registry([*self.references[:-1], hardlink_record])
        self.rebind()
        with self.assertRaises((ValueError, RuntimeError)):
            self.binding()

        self.registry.write_bytes(b"{")
        self.rebind()
        with self.assertRaises((ValueError, RuntimeError)):
            self.binding()

        self.write_registry(self.references)
        self.rebind()
        self.assertEqual(len(self.binding().references), len(self.references))
