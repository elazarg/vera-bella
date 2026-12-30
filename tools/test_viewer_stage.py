import gzip
import json
from pathlib import Path
import random
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOLS = Path(__file__).resolve().parent


class ViewerStageTest(unittest.TestCase):
    def test_guided_examples_match_the_recordings(self):
        examples = TOOLS.parent / "render/examples"
        manifest = json.loads((examples / "index.json").read_bytes())
        self.assertEqual(manifest["total_bytes"], sum(e["bytes"] for e in manifest["entries"]))
        for entry in manifest["entries"]:
            with self.subTest(file=entry["file"]):
                raw = (examples / entry["file"]).read_bytes()
                replay = json.loads(raw)
                meta = replay["meta"]
                self.assertEqual(entry["bytes"], len(raw))
                for field in ("build", "seed", "scenario"):
                    self.assertEqual(entry[field], meta[field])
                self.assertEqual(manifest["build"], meta["build"])
                self.assertEqual(entry["pack"], {"id": meta["pack"], "hash": meta["pack_hash"]})
                self.assertEqual(manifest["hz"], meta["hz"])
                self.assertEqual(manifest["thin_s"], meta["options"]["thin_s"])
                self.assertEqual(entry["duration_s"], replay["duration"])
                self.assertEqual(entry["outcome"], replay["outcome"])
                self.assertEqual([s["strength"] for s in entry["sides"]],
                                 [sum(p["side"] == i for p in replay["persons"]) for i in range(len(meta["sides"]))])

    def test_guided_transfer_follows_the_shared_patient_through_release(self):
        examples = TOOLS.parent / "render/examples"
        manifest = json.loads((examples / "index.json").read_bytes())
        entry = next(e for e in manifest["entries"] if e["scenario"] == "drill-team-patient-transfer")
        replay = json.loads((examples / entry["file"]).read_bytes())
        a, b = replay["care"]
        self.assertNotEqual(a["carrier"], b["carrier"])
        for row in (a, b):
            self.assertEqual((row["patient"], row["pickup_s"], row["release_s"]), (2, 3.5, 28))
        cues = [entry["opening"], *entry["opening"]["chapters"]]
        self.assertEqual([c["time_s"] for c in cues], [3, a["pickup_s"], 12, a["release_s"]])
        self.assertTrue(all(c["paused"] and c["follow"] == a["patient"] for c in cues))
        self.assertEqual(replay["duration"], 33)

    def test_guided_relay_is_self_contained(self):
        import base64
        import re
        examples = TOOLS.parent / "render/examples"
        manifest = json.loads((examples / "index.json").read_bytes())
        entry = next(e for e in manifest["entries"] if e["file"] == manifest["featured"])
        raw = (examples / entry["file"]).read_bytes()
        replay = json.loads(raw)
        opening = entry["opening"]
        cues = [opening, *opening["chapters"]]
        self.assertEqual([(c["trace"], c["time_s"], c["paused"]) for c in cues],
                         [(0, 8, True), (1, 8, True), (2, 8, True), (0, 18, True)])
        trace = replay["trace"]
        self.assertEqual([r[2] for r in trace if r[1] == "adopt" and r[3] == 1], [1])
        self.assertEqual([(r[2], r[5]) for r in trace if r[0] == 7.5 and r[1] == "recv"], [(1, "a"), (2, "o")])
        self.assertEqual([r[0] for r in trace if r[1] == "recv" and r[-1] == "ack"], [10, 18])
        with tempfile.TemporaryDirectory() as d:
            output = Path(d) / "relay.html"
            subprocess.run([sys.executable, "-B", TOOLS / "viewer-offline", "--manifest",
                            examples / "index.json", manifest["featured"], "--watch", "--out", output], check=True)
            html = output.read_text()
            self.assertIn('<html lang="en" data-watch>', html)
            textures = json.loads(re.search(r'globalThis\.rbTextures = (.+);\n', html)[1])
            for name in ("meadow.webp", "crop.webp", "shrub_01.webp", "kloofendal.webp"):
                mime, encoded = textures[name].split(",", 1)
                self.assertEqual(mime, "data:image/webp;base64")
                self.assertEqual(base64.b64decode(encoded), (examples.parent / "textures" / name).read_bytes())
            data = json.loads(re.search(r'const recordings = (.+);\n', html)[1])
            payload = base64.b64decode(data["gallery/" + entry["file"]])
            self.assertEqual(gzip.decompress(payload) if payload.startswith(b"\x1f\x8b") else payload, raw)

    def test_offline_viewer_retains_chapters_and_only_selected_replay(self):
        import base64
        import re
        import runpy
        offline = runpy.run_path(str(TOOLS / "viewer-offline"))
        with tempfile.TemporaryDirectory() as directory:
            gallery = Path(directory) / "gallery"
            gallery.mkdir()
            payload = b'{"schema_version":3}'
            packed = gzip.compress(payload)
            (gallery / "a").write_bytes(packed[:1])
            (gallery / "b").write_bytes(packed[1:])
            entry = dict(file="full.json", parts=["a", "b"], bytes=len(payload),
                         pack={"id": "test"}, film={"file": "unused.webm"},
                         opening={"time_s": 2, "chapters": [{"time_s": 4, "label": "</script>"}]})
            offline["STAGE"]["stage_replay"].__globals__["ROOT"] = directory
            page = offline["export"]({"entries": [entry, {"file": "other.json"}]}, entry)
            pattern = r'const recordings = (.+);\n'
            encoded = json.loads(re.search(pattern, page)[1])["gallery/full.json"]
            self.assertEqual(gzip.decompress(base64.b64decode(encoded)), payload)
            files = json.loads(re.search(r'const files = (.+);\n', page)[1])
            manifest = files["gallery/index.json"]
            self.assertEqual(manifest["featured"], "full.json")
            self.assertEqual(len(manifest["entries"]), 1)
            single = manifest["entries"][0]
            self.assertEqual(single["opening"], entry["opening"])
            self.assertNotIn("parts", single)
            self.assertNotIn("film", single)
            self.assertNotIn('"</script>"', page)
            self.assertNotIn('src="js/main.js"', page)

            other = dict(file="more.json", bytes=2, pack={"id": "second"})
            (gallery / "more.json").write_bytes(b"{}")
            pair = offline["export"]({}, entry, other)
            recordings = json.loads(re.search(pattern, pair)[1])
            self.assertEqual(list(recordings), ["gallery/full.json", "gallery/more.json"])
            self.assertEqual(base64.b64decode(recordings["gallery/more.json"]), b"{}")
            with self.assertRaises(ValueError):
                offline["export"]({}, entry, entry)

    def test_offline_simulations_share_engine_and_pack_with_recordings(self):
        import base64
        import hashlib
        import re
        import runpy
        export = runpy.run_path(str(TOOLS / "viewer-offline"))["export"]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            gallery, sim = root / "gallery", root / "sim"
            gallery.mkdir()
            sim.mkdir()
            engine = gzip.compress(b"test engine")
            pack = gzip.compress(b"test pack")
            (sim / "engine.json").write_bytes(engine)
            (sim / "test.pack.json").write_bytes(pack)
            (gallery / "recorded.json").write_bytes(b"{}")
            live = dict(file="one.live", pack={"id": "test"}, live=True, bytes=0,
                        sim={"args": ["--seed", "1"], "snapshots": [{"file": "missing.snap"}]})
            second = dict(live, file="two.live")
            replay = dict(file="recorded.json", pack=live["pack"], bytes=2)
            manifest = dict(sim={"engine_sha256": hashlib.sha256(b"test engine").hexdigest()})
            page = export(manifest, live, second, replay, source_dir=gallery)
            files = json.loads(re.search(r'const files = (.+);\n', page)[1])
            recordings = json.loads(re.search(r'const recordings = (.+);\n', page)[1])
            self.assertEqual({k: base64.b64decode(v) for k, v in recordings.items()}, {
                "sim/engine.json": engine, "sim/test.pack.json": pack, "gallery/recorded.json": b"{}"})
            index = files["gallery/index.json"]
            self.assertEqual(index["featured"], "one.live")
            self.assertEqual(index["sim"]["runs"], 2)
            self.assertEqual(index["entries"][0]["sim"], {"args": ["--seed", "1"], "snapshots": []})
            self.assertEqual(len(live["sim"]["snapshots"]), 1)
            src, out = gallery / "index.json", root / "viewer.html"
            src.write_text(json.dumps(dict(manifest, entries=[live, second, replay], featured="two.live")))
            for args, names in [
                (["--simulated"], ["two.live", "one.live"]),
                (["recorded.json", "--all"], ["recorded.json", "two.live", "one.live"]),
            ]:
                subprocess.run([sys.executable, "-B", TOOLS / "viewer-offline", "--manifest",
                                src, *args, "--out", out], check=True)
                published = json.loads(re.search(r'const files = (.+);\n', out.read_text())[1])
                self.assertEqual([e["file"] for e in published["gallery/index.json"]["entries"]], names)
            (sim / "engine.json").write_bytes(b"different engine")
            with self.assertRaisesRegex(ValueError, "engine does not match"):
                export(manifest, live, source_dir=gallery)

    def test_shared_films_are_staged_once_and_must_fit(self):
        import runpy
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "gallery" / "films"
            source.mkdir(parents=True)
            (source / "test.webm").write_bytes(b"video")
            stage = runpy.run_path(str(TOOLS / "viewer-stage"))["stage_films"]
            stage.__globals__["ROOT"] = str(root)
            out = root / "out"
            entry = {"film": {"file": "films/test.webm"}}
            result = stage([{}, entry, entry], out, 5)
            self.assertEqual([name for name, _ in result], ["gallery/films/test.webm"])
            self.assertEqual(Path(result[0][1]).read_bytes(), b"video")
            with self.assertRaises(ValueError):
                stage([entry], out, 4)
            with self.assertRaises(FileExistsError):
                stage([entry], out, 5)
            for name in ["../escape.webm", "index.json", "/absolute", "films//test.webm"]:
                with self.assertRaises(ValueError):
                    stage([{"film": {"file": name}}], out, 5)

    def test_payload_formats_and_local_integrity(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            (root / "tools").mkdir()
            tool = root / "tools" / "viewer-stage"
            shutil.copyfile(TOOLS / "viewer-stage", tool)
            shutil.copyfile(TOOLS / "replay-audit", tool.with_name("replay-audit"))
            render = root / "render"
            source = render / "gallery"
            (source / "nested").mkdir(parents=True)
            (render / "index.html").write_text("viewer fixture", encoding="utf-8")
            rng = random.Random(0)
            originals = {
                "nested/plain.json": b"plain" * 5,
                "empty.json": b"",
                "compress.json": b"repeat" * 800,
                "gzip-parts.json": rng.randbytes(2500) + b"repeat" * 800,
                "raw-parts.json": rng.randbytes(2700),
            }
            for name, content in originals.items():
                (source / name).write_bytes(content)
            (source / "index.json").write_text(json.dumps({"entries": [
                {"file": name, "bytes": len(data), "transfer_bytes": 1}
                for name, data in originals.items()
            ]}), encoding="utf-8")

            def stage(out, *options):
                subprocess.run([sys.executable, str(tool), "--out", str(out),
                                "--max-mb", "0.0009765625", *options], check=True, capture_output=True)
                return json.loads((out / "gallery/index.json").read_text())

            out = root / "staged"
            manifest = stage(out)
            self.assertEqual(stage(root / "again"), manifest)
            entries = {entry["file"]: entry for entry in manifest["entries"]}
            self.assertNotIn("parts", entries["nested/plain.json"])
            self.assertNotIn("parts", entries["empty.json"])
            self.assertEqual(entries["compress.json"]["parts"], ["compress.json.gz"])
            self.assertEqual(entries["gzip-parts.json"]["parts"], [
                f"gzip-parts.json.gz.part{k}" for k in (1, 2, 3)
            ])
            self.assertEqual(entries["raw-parts.json"]["parts"], [
                f"raw-parts.p{k}.json" for k in (1, 2, 3)
            ])
            for name, entry in entries.items():
                parts = entry.get("parts", [name])
                raw = [(out / "gallery" / path).read_bytes() for path in parts]
                self.assertTrue(all(len(part) <= 1024 for part in raw))
                self.assertEqual(raw, [(root / "again" / "gallery" / path).read_bytes() for path in parts])
                data = b"".join(raw)
                if "transfer_bytes" in entry:
                    self.assertEqual(entry["transfer_bytes"], len(data))
                    self.assertLess(len(data), len(originals[name]))
                    data = gzip.decompress(data)
                self.assertEqual(data, originals[name])
            self.assertNotIn("transfer_bytes", entries["raw-parts.json"])
            self.assertNotIn("transfer_bytes", entries["nested/plain.json"])
            payloads = (out / "gallery").rglob("*")
            self.assertEqual({p.relative_to(out).as_posix() for p in payloads if p.is_file()},
                             {"gallery/index.json"} | {"gallery/" + part for name, entry in entries.items()
                                                       for part in entry.get("parts", [name])})
            served = json.loads((out / "served.json").read_text())
            self.assertEqual(served[-2:], ["index.html", "gallery/index.json"])
            subprocess.run([sys.executable, str(TOOLS / "replay-audit"), str(out / "gallery/index.json"),
                            "--source-dir", str(source)], check=True, capture_output=True)
            stage(out, "--gzip-level", "1")
            subprocess.run([sys.executable, str(TOOLS / "replay-audit"), str(out / "gallery/index.json"),
                            "--source-dir", str(source)], check=True, capture_output=True)


    def test_authoritative_parts_replace_stale_sibling(self):
        import runpy
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            gallery = root / "gallery"
            gallery.mkdir()
            (gallery / "case.json").write_bytes(b"obsolete")
            current = b"complete current replay"
            compressed = gzip.compress(current)
            (gallery / "p1").write_bytes(compressed[:1])
            (gallery / "p2").write_bytes(compressed[1:])
            entry = dict(file="case.json", bytes=len(current), transfer_bytes=len(compressed),
                         parts=["p1", "p2"])
            stage = runpy.run_path(str(TOOLS / "viewer-stage"))["stage_replay"]
            stage.__globals__["ROOT"] = str(root)
            out = root / "out"
            out.mkdir()
            result = entry.copy()
            stage(result, out, 10)
            data = b"".join((out / part).read_bytes() for part in result["parts"])
            self.assertEqual(gzip.decompress(data), current)
            self.assertEqual(data, compressed)
            (gallery / "index.json").write_text(json.dumps({"entries": [entry]}))
            (out / "index.json").write_text(json.dumps({"entries": [result]}))
            subprocess.run([sys.executable, str(TOOLS / "replay-audit"), str(out / "index.json"),
                            "--source-dir", str(gallery)], check=True, capture_output=True)
            with self.assertRaises(ValueError):
                stage(dict(entry, bytes=1), out, 10)
            with self.assertRaises(FileNotFoundError):
                stage(dict(entry, parts=["missing"]), out, 10)
            (gallery / "p1").write_bytes(current[:2])
            (gallery / "p2").write_bytes(current[2:])
            result = dict(entry, transfer_bytes=len(current))
            stage(result, out, 200)
            self.assertEqual((out / "case.json").read_bytes(), current)
            self.assertNotIn("parts", result)


if __name__ == "__main__":
    unittest.main()
