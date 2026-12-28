"""Kept for existing habits and links: packaging now lives in package.py."""
import pathlib
import runpy

runpy.run_path(str(pathlib.Path(__file__).with_name("package.py")), run_name="__main__")
