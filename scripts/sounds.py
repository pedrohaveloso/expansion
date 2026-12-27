#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy>=2", "scipy>=1.14"]
# ///
"""Mixes the recordings listed in assets/sounds/LICENSE.txt into the sounds of the game.

usage: scripts/sounds.py RECORDINGS [OUTPUT]

RECORDINGS holds one folder for each source: sfx, metal, bang and commons. Needs ffmpeg.
Sound does not cross vacuum: what is heard is the ship itself, so every take is slowed down to
the size of the real thing, laid over the shove it gives the hull, and dulled by the plating.
"""

import subprocess
import sys
from pathlib import Path

import numpy as np
from scipy import signal

RATE = 44_100
rng = np.random.default_rng(2362)


def load(name: str, pitch: float = 1.0) -> np.ndarray:
    """A recording in mono, trimmed, with `pitch` below 1 making it longer and deeper."""
    path = next(SOURCE.glob(f"{name}.*"))
    command = ["ffmpeg", "-v", "error", "-i", path, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"]
    raw = subprocess.run(command, capture_output=True, check=True).stdout
    wave = np.frombuffer(raw, dtype=np.float32).astype(float)
    loud = np.flatnonzero(np.abs(wave) > np.abs(wave).max() * 0.03)
    wave = wave[max(loud[0] - 40, 0) :]
    steps = np.arange(0, len(wave) - 1, pitch)
    wave = np.interp(steps, np.arange(len(wave)), wave)
    return wave / np.abs(wave).max()


def seconds(length: float) -> np.ndarray:
    return np.arange(int(length * RATE)) / RATE


def fading(wave: np.ndarray, pace: float) -> np.ndarray:
    return wave * np.exp(-np.arange(len(wave)) / RATE * pace)


def low(wave: np.ndarray, cutoff: float, order: int = 2) -> np.ndarray:
    return signal.sosfilt(signal.butter(order, cutoff, fs=RATE, output="sos"), wave)


def high(wave: np.ndarray, cutoff: float) -> np.ndarray:
    return signal.sosfilt(signal.butter(2, cutoff, "highpass", fs=RATE, output="sos"), wave)


def noise(length: float) -> np.ndarray:
    return rng.normal(0, 0.35, int(length * RATE))


def shove(length: float, top: float, bottom: float, slide: float, fade: float) -> np.ndarray:
    """The hull being pushed: a tone that falls from `top` to `bottom` hertz."""
    t = seconds(length)
    phase = bottom * t + (top - bottom) / slide * (1 - np.exp(-t * slide))
    return np.sin(2 * np.pi * phase) * np.exp(-t * fade)


def ring(length: float, partials: list[tuple[float, float, float]]) -> np.ndarray:
    """Plates left vibrating: frequency, strength and how fast each dies."""
    t = seconds(length)
    return sum(a * np.sin(2 * np.pi * f * t + f) * np.exp(-t * d) for f, a, d in partials)


def mix(length: float, *layers: tuple[float, float, np.ndarray]) -> np.ndarray:
    """Layers given as start in seconds, gain and wave."""
    out = np.zeros(int(length * RATE))
    for start, gain, wave in layers:
        at = int(start * RATE)
        part = wave[: max(len(out) - at, 0)]
        out[at : at + len(part)] += gain * part
    return out


def room(wave: np.ndarray, size: float, wet: float) -> np.ndarray:
    """Echo of the compartments: dense noise that dies in `size` seconds."""
    tail = noise(size * 1.6) * np.exp(-seconds(size * 1.6) * 5.5 / size)
    tail = low(tail, 1_600)
    echo = signal.fftconvolve(wave, tail)[: len(wave)]
    return wave + wet * echo / (np.abs(echo).max() + 1e-9) * np.abs(wave).max()


def finish(wave: np.ndarray, drive: float = 1.6, fade: float = 0.12) -> np.ndarray:
    """Squashed the way a struck structure squashes, and faded to nothing."""
    if fade:
        # Loops were filtered before their ends were joined.
        wave = high(wave, 24)
    wave = np.tanh(wave / np.abs(wave).max() * drive)
    if fade:
        count = int(fade * RATE)
        wave[-count:] *= np.linspace(1, 0, count)
    return wave / np.abs(wave).max() * 0.94


def looped(wave: np.ndarray, blend: float = 0.25) -> np.ndarray:
    """Ends that meet: the tail is folded over the beginning."""
    wave = high(wave, 24)
    count = int(blend * RATE)
    ramp = np.sqrt(np.linspace(0, 1, count))
    body = wave[: len(wave) - count].copy()
    body[:count] = body[:count] * ramp + wave[len(wave) - count :] * ramp[::-1]
    return body


def save(name: str, wave: np.ndarray, quality: int = 4) -> None:
    raw = (wave * 32_000).astype("<i2").tobytes()
    source = ["-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-"]
    target = ["-c:a", "libvorbis", "-q:a", str(quality), "-map_metadata", "-1", OUTPUT / f"{name}.ogg"]
    subprocess.run(["ffmpeg", "-v", "error", "-y", *source, *target], input=raw, check=True)


def cannons() -> None:
    """Defence cannons: thirty blows a second, each a real shot over the knock of the bolt."""
    length, blows = 2.25, 30
    shots = [load(f"bang/shot_0{n}", p) for n, p in ((1, 0.72), (2, 0.66), (3, 0.7))]
    bolts = [load(f"metal/hammer_0{n}", 0.6) for n in (2, 3, 4)]
    out = np.zeros(int((length + 0.5) * RATE))
    for blow in range(int(length * blows) + 8):
        at = int((blow / blows + rng.uniform(0, 0.0024)) * RATE)
        for bank, gain, keep in ((shots, 1.0, 0.11), (bolts, 0.42, 0.05)):
            wave = bank[rng.integers(len(bank))][: int(keep * RATE)]
            wave = fading(wave, 26)
            part = wave[: max(len(out) - at, 0)]
            out[at : at + len(part)] += part * gain * rng.uniform(0.72, 1.0)
        kick = shove(0.09, 170, 64, 60, 42) * rng.uniform(0.8, 1.0)
        part = kick[: max(len(out) - at, 0)]
        out[at : at + len(part)] += part * 0.9
    out = low(out, 3_200)[int(0.2 * RATE) : int((0.2 + length) * RATE)]
    save("pdc", finish(looped(out), 1.5, 0))


def railgun() -> None:
    """Capacitors let go, the slug leaves, and the spine of the ship answers."""
    for take, (shot, slam) in enumerate(
        (
            ("bang/cannon_01", "sfx/slam_03"),
            ("bang/cannon_02", "sfx/slam_02"),
            ("bang/cannon_04", "sfx/slam_06"),
        )
    ):
        whine = shove(0.5, 3_400, 160, 16, 9) * 0.5 + high(noise(0.5), 2_500) * np.exp(-seconds(0.5) * 30)
        spine = ring(2.8, [(62, 0.5, 2.0), (97 + take * 3, 0.4, 2.4), (151, 0.25, 3.2), (238, 0.12, 4.5)])
        out = mix(
            2.8,
            (0.0, 0.55, whine),
            (0.012, 1.0, load(shot, 0.52)),
            (0.012, 0.8, load(slam, 0.5)),
            (0.0, 1.25, shove(2.8, 190, 33, 12, 2.8)),
            (0.03, 0.5, spine),
            (0.34, 0.28, load("metal/metal_close_01", 0.6)),
        )
        save(f"rail{take}", finish(room(low(out, 5_200), 1.1, 0.30), 2.0))


def launches() -> None:
    """A door, a shove of cold gas, and a missile gone."""
    for take, clunk in enumerate(("metal/lock_open_01", "metal/metal_open_01")):
        t = seconds(1.9)
        gas = low(high(noise(1.9), 260), 3_400) * np.minimum(t * 14, 1) * np.exp(-t * 2.9)
        out = mix(
            1.9,
            (0.0, 0.7, load(clunk, 0.62)),
            (0.10, 0.9, load("sfx/door_close_02", 0.55)),
            (0.12, 0.9, shove(1.6, 130, 44, 20, 7)),
            (0.13, 0.75, gas),
        )
        save(f"launch{take}", finish(room(low(out, 4_200), 0.7, 0.22), 1.6))


def hits() -> None:
    """Rounds on the plating, from small to the kind that crosses the ship."""
    for take, hit in enumerate(
        ("metal_hit_01", "metal_hit_03", "metal_hit_04", "metal_sheet_02", "metal_sheet_05")
    ):
        out = mix(0.5, (0, 1.0, load(f"metal/{hit}", 0.8)), (0, 0.5, shove(0.4, 260, 90, 50, 18)))
        save(f"ping{take}", finish(room(low(out, 5_000), 0.4, 0.25), 1.3, 0.06))
    for take, (slam, fall) in enumerate(
        (
            ("sfx/slam_02", "metal/metal_falling_01"),
            ("sfx/slam_03", "metal/metal_falling_02"),
            ("sfx/slam_07", "metal/misc_07"),
        )
    ):
        groan = load("sfx/door_01" if take else "sfx/door_02", 0.33)
        out = mix(
            3.2,
            (0.0, 1.0, load(slam, 0.48)),
            (0.0, 0.9, load("bang/cannon_05", 0.45)),
            (0.0, 1.2, shove(3.0, 150, 32, 15, 2.4)),
            (0.09, 0.5, load(fall, 0.6)),
            (0.35, 0.22, fading(low(groan, 700), 0.9)),
        )
        save(f"slam{take}", finish(room(low(out, 4_000), 1.3, 0.35), 2.1))


def explosions() -> None:
    for take, name in enumerate(("Explosions-LS100150", "Explosions-LS100152")):
        blast = load(f"commons/{name}", 0.55)[: int(3.6 * RATE)]
        blast = fading(blast, 0.9)
        out = mix(
            3.8,
            (0.0, 1.0, blast),
            (0.0, 0.8, load("commons/Explosion-LS100155", 0.42)),
            (0.0, 1.2, shove(3.6, 96, 25, 7, 1.5)),
        )
        save(f"boom{take}", finish(room(low(out, 2_200), 1.8, 0.40), 2.0, 0.4))


def special_weapons() -> None:
    for take, shot in enumerate(("bang/cannon_04", "bang/cannon_01")):
        # The breech opens, throws the case out and closes again.
        out = mix(
            2.2,
            (0.0, 1.1, load(shot, 0.62)),
            (0.0, 1.1, shove(1.8, 165, 42, 16, 4.2)),
            (0.72, 0.34, load("metal/metal_open_01", 0.8)),
            (1.12, 0.42, load("metal/metal_close_01", 0.72)),
        )
        save(f"howitzer{take}", finish(room(low(out, 4_600), 0.9, 0.3), 1.9))
    for take, name in enumerate(("fw_01", "fw_02", "fw_03")):
        t = seconds(0.9)
        gas = low(high(noise(0.9), 420), 5_200) * np.minimum(t * 40, 1) * np.exp(-t * 5.5)
        out = mix(
            0.9, (0, 0.8, load(f"bang/{name}", 0.8)), (0, 0.7, gas), (0, 0.7, shove(0.6, 210, 80, 30, 11))
        )
        save(f"rocket{take}", finish(low(out, 5_200), 1.5, 0.15))
    out = mix(
        1.0,
        (0, 1.0, load("metal/lock_open_01", 0.7)),
        (0.22, 0.7, load("metal/metal_spring_02", 0.6)),
        (0.22, 0.8, shove(0.6, 110, 55, 20, 9)),
    )
    save("mine", finish(room(low(out, 4_000), 0.6, 0.2), 1.3))
    # A laser makes no noise; its power supply and its pumps do.
    t = seconds(2.25)
    hum = sum(np.sin(2 * np.pi * 120 * n * t + n) / n**1.1 for n in (1, 2, 3, 4, 6, 9))
    sing = np.sin(2 * np.pi * 2_640 * t) * 0.10 + np.sin(2 * np.pi * 3_960 * t) * 0.04
    pumps = low(noise(2.25), 900) * (0.6 + 0.4 * np.sin(2 * np.pi * 8 * t))
    save("laser", finish(looped(hum * 0.5 + sing + pumps * 0.7), 1.2, 0))


def hangar() -> None:
    t = seconds(2.0)
    steam = low(high(noise(2.0), 700), 4_800) * np.minimum(t * 5, 1) * np.exp(-t * 2.4)
    out = mix(
        2.0,
        (0.0, 0.6, load("sfx/machine_01", 0.6)),
        (0.18, 0.8, steam),
        (0.42, 1.0, load("metal/metal_slam_01", 0.5)),
        (0.42, 1.1, shove(1.4, 120, 40, 14, 5)),
    )
    save("catapult", finish(room(low(out, 4_200), 1.0, 0.3), 1.6))
    out = mix(
        1.8,
        (0.0, 1.0, load("sfx/slam_05", 0.5)),
        (0.0, 1.0, shove(1.2, 100, 42, 16, 6)),
        (0.36, 0.6, load("sfx/door_close_04", 0.6)),
        (0.62, 0.5, load("metal/lock_open_01", 0.7)),
    )
    save("clamps", finish(room(low(out, 3_600), 1.0, 0.3), 1.5))


def engines() -> None:
    """Drive and thrusters: a roar with the crackle of a large nozzle in it."""
    length = 4.5
    t = seconds(length)
    brown = np.cumsum(rng.normal(0, 1, len(t)))
    brown = high(brown, 30)
    brown /= np.abs(brown).max()
    crackle = np.zeros(len(t))
    for at in rng.integers(0, len(t) - 2_000, 420):
        crackle[at : at + 1_600] -= np.exp(-np.arange(1_600) / 180) * rng.uniform(0.2, 1.0)
    roar = low(noise(length), 420) * (1 + 0.25 * low(noise(length), 6) * 8)
    out = brown * 1.4 + low(crackle, 900) * 0.30 + roar * 1.5 + 0.10 * np.sin(2 * np.pi * 38 * t)
    save("drive", finish(looped(low(out, 1_100), 0.5), 1.4, 0))
    jet = low(high(noise(2.5), 180), 2_600) * (1 + 0.5 * low(noise(2.5), 14) * 4)
    save("thruster", finish(looped(jet, 0.5), 1.2, 0))


def coilgun() -> None:
    """One knock for each magnet the slug passes, each sooner than the last, and no blast."""
    for take, magnets in enumerate((5, 6)):
        out = np.zeros(int(1.9 * RATE))
        at = 0.02
        for magnet in range(magnets):
            knock = shove(0.4, 300 + 70 * magnet, 70 + 12 * magnet, 40, 13)
            start = int(at * RATE)
            out[start : start + len(knock)] += knock * (0.45 + 0.55 * magnet / magnets)
            at += 0.055 * 0.78**magnet
        hum = ring(1.9, [(100, 0.5, 3.0), (200, 0.3, 3.6), (302 + take * 7, 0.15, 4.5)])
        frame = ring(1.9, [(58, 0.6, 2.4), (133, 0.3, 3.4), (221, 0.12, 5.0)])
        out = mix(1.9, (0.0, 1.0, out), (0.0, 0.35, hum), (at, 0.8, frame), (at, 1.0, shove(1.7, 150, 34, 14, 3.4)))
        save(f"coil{take}", finish(room(low(out, 3_800), 0.9, 0.28), 1.9))


def controls() -> None:
    save("click", finish(low(load("sfx/switch_01", 1.0)[: int(0.16 * RATE)], 7_000), 1.0, 0.04))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    SOURCE = Path(sys.argv[1])
    OUTPUT = Path(sys.argv[2] if len(sys.argv) > 2 else "assets/sounds")
    for part in (cannons, railgun, launches, hits, explosions, special_weapons, hangar, engines, controls, coilgun):
        part()
