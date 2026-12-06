#!/usr/bin/env python3
"""Build `vendor/pymodel/` from the PyModel 1.0 sdist.

Reproducible: pin the sdist by sha256, unpack, keep only what this repo uses,
apply the Python 3 port, rewrite the console shims, and write the provenance
note. Re-run after bumping PIN["sha256"] to take a new upstream release.

    python3 vendor/pymodel/scripts/build_from_sdist.py /path/to/PyModel-1.0.tar.gz
"""

import hashlib
import pathlib
import shutil
import stat
import subprocess
import sys
import tarfile

PIN = {
    "name": "PyModel",
    "version": "1.0",
    "sdist": "PyModel-1.0.tar.gz",
    "sha256": "6e99d049550caa1171561395bcf28446ab04aaae7e3f661ffe8d75b2b9d939fc",
    "sha256_source": "PyPI files.pythonhosted.org, PyModel-1.0 sdist",
}

# Package modules kept: the whole `pymodel` package.
# Sample kept: PowerSwitch, which needs no graphviz. Its svg/, pdf/, ps/ and
# test_exception.py are upstream generated graphics or a py2-only driver.
SAMPLE_SKIP = {"svg", "pdf", "ps", "test_exception.py", "test_exception.ref",
               "test_graphics.py", "test_graphics.ref",
               "test_viewer.py", "test_viewer.ref"}

SHIMS = {"pmt": "pmt", "pma": "pma", "pmg": "pmg", "pmv": "pmv"}

REPO = pathlib.Path(__file__).resolve().parents[3]
VENDOR = REPO / "vendor" / "pymodel"


def sha256(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def extract_sdist(archive):
    digest = sha256(archive)
    if digest != PIN["sha256"]:
        raise SystemExit(f"sha256 mismatch: got {digest}, pinned {PIN['sha256']}")
    work = pathlib.Path(f"/tmp/pymodel-build-{digest[:12]}")
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    with tarfile.open(archive) as tf:
        tf.extractall(work, filter="data")
    src = work / f"{PIN['name']}-{PIN['version']}"
    if not src.is_dir():
        raise SystemExit(f"expected {src.name}/ inside the sdist")
    return src


def copy_package(src):
    dst = VENDOR / "pymodel"
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(src / "pymodel", dst, ignore=shutil.ignore_patterns("__pycache__"))


def copy_sample(src):
    dst = VENDOR / "samples" / "PowerSwitch"
    if dst.exists():
        shutil.rmtree(dst)
    dst.mkdir(parents=True)
    for item in sorted((src / "samples" / "PowerSwitch").iterdir()):
        if item.name in SAMPLE_SKIP:
            continue
        target = dst / item.name
        if item.is_dir():
            shutil.copytree(item, target)
        else:
            shutil.copy2(item, target)
    return dst


def install_license(src):
    shutil.copy2(src / "LICENSE.txt", VENDOR / "LICENSE")


def write_shims():
    bin_dir = VENDOR / "bin"
    if bin_dir.exists():
        shutil.rmtree(bin_dir)
    bin_dir.mkdir()
    for name, module in SHIMS.items():
        script = bin_dir / name
        script.write_text(
            "#!/usr/bin/env python3\n"
            '"""PyModel console shim, run against the vendored package."""\n'
            "\n"
            "import pathlib\n"
            "import sys\n"
            "\n"
            'sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))\n'
            "\n"
            f"from pymodel.{module} import main\n"
            "\n"
            "main()\n"
        )
        script.chmod(script.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def apply_port():
    script = VENDOR / "scripts" / "port_to_python3.py"
    result = subprocess.run([sys.executable, str(script), str(VENDOR / "pymodel")],
                            capture_output=True, text=True, check=True)
    return result.stdout


def main(argv):
    if len(argv) != 2:
        raise SystemExit(__doc__)
    src = extract_sdist(pathlib.Path(argv[1]))
    copy_package(src)
    copy_sample(src)
    install_license(src)
    write_shims()
    log = apply_port()
    (VENDOR / "PORT_LOG.txt").write_text(log)
    print(log.splitlines()[-1])
    print(f"built {VENDOR}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
