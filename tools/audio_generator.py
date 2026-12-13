#!/usr/bin/env python3
"""Pure-Python procedural SFX & dark-action BGM synthesizer for Minigore 2.

Generates 19 deterministic 44.1 kHz 16-bit PCM WAV files in `assets/audio/`
using only Python standard library modules (`math`, `random`, `struct`, `wave`).
"""

from __future__ import annotations

import argparse
import math
import random
import struct
import wave
from pathlib import Path

SAMPLE_RATE = 44100
TWO_PI = 2.0 * math.pi


def _clamp(v: float, lo: float = -1.0, hi: float = 1.0) -> float:
    return lo if v < lo else (hi if v > hi else v)


def _soft_limit(samples: list[float], peak_target: float = 0.86) -> list[float]:
    """Apply smooth tanh saturation and peak normalize below clipping."""
    shaped = [math.tanh(s * 1.15) for s in samples]
    peak = max((abs(s) for s in shaped), default=0.0)
    if peak > 1e-6:
        scale = min(1.0, peak_target / peak) if peak > peak_target else (peak_target / peak)
        shaped = [s * scale for s in shaped]
    return shaped


def _apply_fade_edges(samples: list[float], fade_samples: int = 128) -> list[float]:
    n = len(samples)
    if n < fade_samples * 2:
        fade_samples = max(1, n // 4)
    out = list(samples)
    for i in range(fade_samples):
        g = 0.5 * (1.0 - math.cos(math.pi * i / fade_samples))
        out[i] *= g
        out[n - 1 - i] *= g
    return out


def _env_ad(t: float, attack: float, decay: float, dur: float) -> float:
    if t < 0.0 or t > dur:
        return 0.0
    if t < attack and attack > 0.0:
        return t / attack
    rem = dur - t
    tail = math.exp(-max(0.0, t - attack) / max(1e-4, decay))
    end_fade = min(1.0, rem / 0.008)
    return tail * end_fade


def _lowpass(samples: list[float], cutoff_hz: float) -> list[float]:
    rc = 1.0 / (TWO_PI * max(20.0, cutoff_hz))
    dt = 1.0 / SAMPLE_RATE
    alpha = dt / (rc + dt)
    y = 0.0
    out = [0.0] * len(samples)
    for i, x in enumerate(samples):
        y = y + alpha * (x - y)
        out[i] = y
    return out


def _highpass(samples: list[float], cutoff_hz: float) -> list[float]:
    rc = 1.0 / (TWO_PI * max(20.0, cutoff_hz))
    dt = 1.0 / SAMPLE_RATE
    alpha = rc / (rc + dt)
    y = 0.0
    prev_x = 0.0
    out = [0.0] * len(samples)
    for i, x in enumerate(samples):
        y = alpha * (y + x - prev_x)
        prev_x = x
        out[i] = y
    return out


def _bandpass(samples: list[float], low_hz: float, high_hz: float) -> list[float]:
    return _lowpass(_highpass(samples, low_hz), high_hz)


def _write_wav_mono(path: Path, samples: list[float]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    pcm = _soft_limit(samples)
    buf = struct.pack(f"<{len(pcm)}h", *(int(_clamp(s) * 32767.0) for s in pcm))
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(SAMPLE_RATE)
        wf.writeframes(buf)


def _write_wav_stereo(path: Path, left: list[float], right: list[float]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    peak = max(
        max((abs(s) for s in left), default=0.0),
        max((abs(s) for s in right), default=0.0),
    )
    scale = 0.85 / max(peak, 1e-6)
    interleaved: list[int] = []
    for l_val, r_val in zip(left, right):
        interleaved.append(int(_clamp(math.tanh(l_val * scale)) * 32767.0))
        interleaved.append(int(_clamp(math.tanh(r_val * scale)) * 32767.0))
    buf = struct.pack(f"<{len(interleaved)}h", *interleaved)
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(SAMPLE_RATE)
        wf.writeframes(buf)


def _gunshot_layer(rng: random.Random, dur: float, f0: float, f1: float, body_decay: float, crack_decay: float, lp_hz: float) -> list[float]:
    n = int(SAMPLE_RATE * dur)
    noise = [rng.uniform(-1.0, 1.0) for _ in range(n)]
    filtered = _bandpass(noise, 180.0, lp_hz)
    out = [0.0] * n
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        freq = f1 + (f0 - f1) * math.exp(-t / 0.025)
        phase += TWO_PI * freq / SAMPLE_RATE
        thump = math.sin(phase) * _env_ad(t, 0.002, body_decay, dur)
        crack = filtered[i] * _env_ad(t, 0.001, crack_decay, dur)
        out[i] = 0.75 * thump + 0.95 * crack
    return _apply_fade_edges(out, 64)


def gen_pistol_fire(rng: random.Random) -> list[float]:
    return _gunshot_layer(rng, 0.24, 340.0, 72.0, 0.045, 0.055, 5200.0)


def gen_shotgun_fire(rng: random.Random) -> list[float]:
    blast = _gunshot_layer(rng, 0.48, 220.0, 44.0, 0.11, 0.14, 3400.0)
    # Add sub punch + mechanical pump click at 0.28s
    for i in range(len(blast)):
        t = i / SAMPLE_RATE
        blast[i] += 0.55 * math.sin(TWO_PI * 52.0 * t) * _env_ad(t, 0.003, 0.12, 0.45)
        if 0.27 <= t <= 0.35:
            lt = t - 0.27
            blast[i] += 0.3 * math.sin(TWO_PI * 1150.0 * lt) * _env_ad(lt, 0.002, 0.02, 0.08)
    return _apply_fade_edges(blast, 64)


def gen_rifle_fire(rng: random.Random) -> list[float]:
    return _gunshot_layer(rng, 0.22, 420.0, 88.0, 0.038, 0.048, 6800.0)


def gen_minigun_fire(rng: random.Random) -> list[float]:
    n = int(SAMPLE_RATE * 0.14)
    noise = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 350.0, 6200.0)
    out = [0.0] * n
    for i in range(n):
        t = i / SAMPLE_RATE
        motor = 0.25 * math.sin(TWO_PI * 190.0 * t)
        punch = math.sin(TWO_PI * (260.0 * math.exp(-t * 45.0) + 75.0) * t) * _env_ad(t, 0.001, 0.028, 0.14)
        out[i] = punch * 0.8 + noise[i] * _env_ad(t, 0.001, 0.032, 0.14) + motor * _env_ad(t, 0.005, 0.05, 0.14)
    return _apply_fade_edges(out, 48)


def gen_grenade_fire(rng: random.Random) -> list[float]:
    n = int(SAMPLE_RATE * 0.42)
    noise = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 120.0, 1400.0)
    out = [0.0] * n
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        freq = 165.0 - 95.0 * min(1.0, t / 0.18)
        phase += TWO_PI * freq / SAMPLE_RATE
        thunk = math.sin(phase) * _env_ad(t, 0.004, 0.09, 0.42)
        whoosh = noise[i] * _env_ad(t, 0.015, 0.16, 0.42)
        out[i] = 0.85 * thunk + 0.65 * whoosh
    return _apply_fade_edges(out, 64)


def gen_chainsaw_loop(rng: random.Random) -> list[float]:
    """Exact integer-cycle seamless 1.0s chainsaw engine loop."""
    dur = 1.0
    n = int(SAMPLE_RATE * dur)
    base_hz = 64.0  # 64 cycles/sec -> exact seamless phase at 1.0s
    grit = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 600.0, 4200.0)
    out = [0.0] * n
    for i in range(n):
        t = i / SAMPLE_RATE
        lfo = 1.0 + 0.14 * math.sin(TWO_PI * 4.0 * t)
        saw = 0.0
        for h in range(1, 7):
            saw += (1.0 / h) * math.sin(TWO_PI * base_hz * h * t + 0.35 * math.sin(TWO_PI * 8.0 * t))
        out[i] = 0.55 * math.tanh(saw * 1.6) * lfo + 0.22 * grit[i] * lfo
    # Crossfade loop seam gently across 12ms
    xf = int(SAMPLE_RATE * 0.012)
    for i in range(xf):
        a = i / xf
        out[i] = out[i] * a + out[n - xf + i] * (1.0 - a)
    return out


def gen_reload(rng: random.Random) -> list[float]:
    n = int(SAMPLE_RATE * 0.55)
    noise = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 900.0, 5200.0)
    out = [0.0] * n
    events = [(0.02, 920.0, 0.018), (0.19, 1340.0, 0.022), (0.34, 680.0, 0.035)]
    for i in range(n):
        t = i / SAMPLE_RATE
        val = 0.0
        for onset, freq, dec in events:
            if t >= onset:
                lt = t - onset
                env = _env_ad(lt, 0.001, dec, 0.12)
                val += (math.sin(TWO_PI * freq * lt) * 0.55 + noise[i] * 0.65) * env
        out[i] = val
    return _apply_fade_edges(out, 48)


def gen_explosion(rng: random.Random) -> list[float]:
    dur = 1.25
    n = int(SAMPLE_RATE * dur)
    raw_noise = [rng.uniform(-1.0, 1.0) for _ in range(n)]
    low_rumble = _lowpass(raw_noise, 420.0)
    debris = _bandpass(raw_noise, 700.0, 4800.0)
    out = [0.0] * n
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        sub_hz = 32.0 + 110.0 * math.exp(-t / 0.065)
        phase += TWO_PI * sub_hz / SAMPLE_RATE
        sub = math.sin(phase) * _env_ad(t, 0.003, 0.34, dur)
        rumble = low_rumble[i] * _env_ad(t, 0.01, 0.42, dur)
        crack = debris[i] * _env_ad(t, 0.002, 0.18, dur)
        out[i] = 0.9 * sub + 1.15 * rumble + 0.55 * crack
    return _apply_fade_edges(out, 96)


def gen_zombie_groan(rng: random.Random) -> list[float]:
    dur = 0.72
    n = int(SAMPLE_RATE * dur)
    breath = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 220.0, 1100.0)
    out = [0.0] * n
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        f0 = 118.0 - 34.0 * (t / dur) + 4.0 * math.sin(TWO_PI * 5.5 * t)
        phase += TWO_PI * f0 / SAMPLE_RATE
        vocal = math.tanh((math.sin(phase) + 0.6 * math.sin(2.0 * phase) + 0.4 * math.sin(3.0 * phase)) * 1.4)
        env = _env_ad(t, 0.07, 0.28, dur)
        out[i] = (0.72 * vocal + 0.32 * breath[i]) * env
    return _apply_fade_edges(out, 96)


def gen_zombie_hit(rng: random.Random) -> list[float]:
    dur = 0.18
    n = int(SAMPLE_RATE * dur)
    squelch = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 420.0, 2600.0)
    out = [0.0] * n
    for i in range(n):
        t = i / SAMPLE_RATE
        thud = math.sin(TWO_PI * (180.0 * math.exp(-t * 28.0) + 60.0) * t) * _env_ad(t, 0.002, 0.04, dur)
        out[i] = 0.8 * thud + 0.75 * squelch[i] * _env_ad(t, 0.002, 0.045, dur)
    return _apply_fade_edges(out, 48)


def gen_zombie_death(rng: random.Random) -> list[float]:
    dur = 0.65
    n = int(SAMPLE_RATE * dur)
    noise = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 180.0, 1300.0)
    out = [0.0] * n
    phase = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        f0 = 145.0 * math.exp(-t * 1.9) + 42.0
        phase += TWO_PI * f0 / SAMPLE_RATE
        growl = math.tanh(math.sin(phase) * 1.7 + 0.45 * math.sin(2.0 * phase))
        collapse = math.sin(TWO_PI * 58.0 * max(0.0, t - 0.36)) * _env_ad(t - 0.36, 0.005, 0.08, 0.28) if t >= 0.36 else 0.0
        out[i] = (0.68 * growl + 0.35 * noise[i]) * _env_ad(t, 0.02, 0.24, dur) + 0.55 * collapse
    return _apply_fade_edges(out, 80)


def gen_player_hit(rng: random.Random) -> list[float]:
    dur = 0.28
    n = int(SAMPLE_RATE * dur)
    noise = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 250.0, 2200.0)
    out = [0.0] * n
    for i in range(n):
        t = i / SAMPLE_RATE
        grunt = math.sin(TWO_PI * (190.0 - 70.0 * t / dur) * t) * _env_ad(t, 0.004, 0.085, dur)
        sting = math.sin(TWO_PI * 640.0 * t) * _env_ad(t, 0.002, 0.035, dur) * 0.25
        out[i] = 0.75 * grunt + 0.55 * noise[i] * _env_ad(t, 0.002, 0.06, dur) + sting
    return _apply_fade_edges(out, 48)


def gen_coin_pickup(_rng: random.Random) -> list[float]:
    dur = 0.26
    n = int(SAMPLE_RATE * dur)
    out = [0.0] * n
    for i in range(n):
        t = i / SAMPLE_RATE
        freq = 987.77 if t < 0.075 else 1318.51  # B5 -> E6
        lt = t if t < 0.075 else t - 0.075
        env = _env_ad(lt, 0.002, 0.075, dur)
        out[i] = (0.75 * math.sin(TWO_PI * freq * t) + 0.25 * math.sin(TWO_PI * freq * 2.0 * t)) * env
    return _apply_fade_edges(out, 48)


def gen_medkit_pickup(_rng: random.Random) -> list[float]:
    dur = 0.42
    n = int(SAMPLE_RATE * dur)
    notes = [(0.0, 523.25), (0.08, 659.25), (0.16, 783.99)]  # C5 - E5 - G5
    out = [0.0] * n
    for i in range(n):
        t = i / SAMPLE_RATE
        s = 0.0
        for onset, freq in notes:
            if t >= onset:
                lt = t - onset
                s += (0.7 * math.sin(TWO_PI * freq * lt) + 0.2 * math.sin(TWO_PI * freq * 2.0 * lt)) * _env_ad(lt, 0.006, 0.14, dur - onset)
        out[i] = s * 0.55
    return _apply_fade_edges(out, 64)


def gen_rage_activate(rng: random.Random) -> list[float]:
    dur = 0.85
    n = int(SAMPLE_RATE * dur)
    grit = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 300.0, 3600.0)
    out = [0.0] * n
    phase_a = 0.0
    phase_b = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        f_root = 73.42 * (1.0 + 0.8 * min(1.0, t / 0.28))  # D2 rising
        phase_a += TWO_PI * f_root / SAMPLE_RATE
        phase_b += TWO_PI * (f_root * 1.498) / SAMPLE_RATE  # power fifth
        chord = math.tanh((math.sin(phase_a) + math.sin(phase_b) + 0.5 * math.sin(2.0 * phase_a)) * 1.9)
        env = _env_ad(t, 0.04, 0.34, dur)
        out[i] = (0.75 * chord + 0.35 * grit[i]) * env
    return _apply_fade_edges(out, 96)


def gen_boss_roar(rng: random.Random) -> list[float]:
    dur = 1.45
    n = int(SAMPLE_RATE * dur)
    noise = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(n)], 120.0, 1600.0)
    out = [0.0] * n
    p1 = 0.0
    p2 = 0.0
    for i in range(n):
        t = i / SAMPLE_RATE
        f1 = 68.0 - 18.0 * (t / dur) + 5.0 * math.sin(TWO_PI * 7.0 * t)
        p1 += TWO_PI * f1 / SAMPLE_RATE
        p2 += TWO_PI * (f1 * 1.51) / SAMPLE_RATE
        bellow = math.tanh((math.sin(p1) + 0.7 * math.sin(p2) + 0.5 * math.sin(2.0 * p1)) * 2.1)
        trem = 0.8 + 0.2 * math.sin(TWO_PI * 11.0 * t)
        env = _env_ad(t, 0.09, 0.58, dur)
        out[i] = (0.78 * bellow + 0.42 * noise[i]) * trem * env
    return _apply_fade_edges(out, 128)


def gen_ui_click(_rng: random.Random) -> list[float]:
    dur = 0.045
    n = int(SAMPLE_RATE * dur)
    out = [0.0] * n
    for i in range(n):
        t = i / SAMPLE_RATE
        env = _env_ad(t, 0.001, 0.011, dur)
        out[i] = (0.7 * math.sin(TWO_PI * 1240.0 * t) + 0.35 * math.sin(TWO_PI * 2480.0 * t)) * env
    return _apply_fade_edges(out, 24)


def _midi_to_hz(midi: int) -> float:
    return 440.0 * (2.0 ** ((midi - 69) / 12.0))


def gen_bgm_combat(rng: random.Random) -> tuple[list[float], list[float]]:
    """Seamless 8-bar D harmonic minor dark-action combat loop at 128 BPM."""
    bpm = 128.0
    step_sec = 60.0 / bpm / 4.0  # 16th note
    total_steps = 128  # 8 bars * 16 steps
    dur = total_steps * step_sec
    n = int(round(SAMPLE_RATE * dur))

    # D harmonic minor (D2=38, F2=41, G2=43, A2=45, Bb2=46, C#3=49, D3=50)
    bass_pattern = [38, 38, 50, 38, 41, 38, 45, 38, 46, 46, 58, 46, 45, 45, 49, 45]
    arp_pattern = [62, 65, 69, 73, 74, 69, 65, 62, 67, 70, 74, 73, 69, 65, 64, 61]

    left = [0.0] * n
    right = [0.0] * n
    hat_noise = [rng.uniform(-1.0, 1.0) for _ in range(int(SAMPLE_RATE * 0.06))]
    hat_noise = _highpass(hat_noise, 5500.0)
    snare_noise = _bandpass([rng.uniform(-1.0, 1.0) for _ in range(int(SAMPLE_RATE * 0.14))], 800.0, 4200.0)

    for step in range(total_steps):
        s_start = int(round(step * step_sec * SAMPLE_RATE))
        bass_midi = bass_pattern[step % len(bass_pattern)]
        bass_hz = _midi_to_hz(bass_midi)
        arp_hz = _midi_to_hz(arp_pattern[step % len(arp_pattern)])

        # Driving 16th bass + stereo arp
        note_len = min(int(step_sec * 1.15 * SAMPLE_RATE), n - s_start)
        pan = -0.35 if (step % 2 == 0) else 0.35
        for j in range(note_len):
            lt = j / SAMPLE_RATE
            b_env = _env_ad(lt, 0.004, 0.09, step_sec * 1.15)
            bass = math.tanh((math.sin(TWO_PI * bass_hz * lt) + 0.5 * math.sin(TWO_PI * bass_hz * 2.0 * lt)) * 1.35) * b_env * 0.34
            a_env = _env_ad(lt, 0.003, 0.075, step_sec * 1.15)
            arp = (0.6 * math.sin(TWO_PI * arp_hz * lt) + 0.3 * math.sin(TWO_PI * arp_hz * 2.0 * lt)) * a_env * 0.18
            idx = (s_start + j) % n
            left[idx] += bass + arp * (0.5 - pan * 0.5)
            right[idx] += bass + arp * (0.5 + pan * 0.5)

        # Kick on quarter notes (0, 4, 8, 12)
        if step % 4 == 0:
            k_len = min(int(0.18 * SAMPLE_RATE), n)
            k_phase = 0.0
            for j in range(k_len):
                lt = j / SAMPLE_RATE
                f_k = 44.0 + 135.0 * math.exp(-lt / 0.025)
                k_phase += TWO_PI * f_k / SAMPLE_RATE
                kick = math.sin(k_phase) * _env_ad(lt, 0.002, 0.065, 0.18) * 0.55
                idx = (s_start + j) % n
                left[idx] += kick
                right[idx] += kick

        # Snare on beats 2 and 4 (steps 4, 12)
        if step % 8 == 4:
            for j, sn in enumerate(snare_noise):
                lt = j / SAMPLE_RATE
                env = _env_ad(lt, 0.001, 0.045, 0.14)
                body = math.sin(TWO_PI * 185.0 * lt) * _env_ad(lt, 0.001, 0.03, 0.14)
                sig = (sn * 0.34 + body * 0.24) * env
                idx = (s_start + j) % n
                left[idx] += sig * 0.95
                right[idx] += sig * 1.05

        # Crisp off-beat hi-hat
        if step % 2 == 1:
            for j, hn in enumerate(hat_noise):
                lt = j / SAMPLE_RATE
                sig = hn * _env_ad(lt, 0.001, 0.015, 0.06) * 0.14
                idx = (s_start + j) % n
                left[idx] += sig * 1.1
                right[idx] += sig * 0.9

    return left, right


def gen_bgm_menu(_rng: random.Random) -> tuple[list[float], list[float]]:
    """Seamless 8-bar brooding D harmonic minor atmospheric menu loop at 92 BPM."""
    bpm = 92.0
    bar_sec = (60.0 / bpm) * 4.0
    bars = 4
    dur = bar_sec * bars
    n = int(round(SAMPLE_RATE * dur))

    # Progression: Dm -> Bb -> Gm -> A7 (all frequencies locked to integer cycles over dur or smooth crossfade)
    chords = [
        (38, [50, 53, 57, 62]),
        (46, [58, 62, 65, 70]),
        (43, [55, 58, 62, 67]),
        (45, [57, 61, 64, 69]),
    ]
    left = [0.0] * n
    right = [0.0] * n

    for bar_idx, (root_midi, chord_midis) in enumerate(chords):
        b_start = int(round(bar_idx * bar_sec * SAMPLE_RATE))
        b_len = int(round(bar_sec * SAMPLE_RATE))
        root_hz = _midi_to_hz(root_midi)
        for j in range(b_len):
            lt = j / SAMPLE_RATE
            pad_env = math.sin(math.pi * min(1.0, lt / bar_sec)) ** 0.65
            sub = math.sin(TWO_PI * root_hz * lt) * 0.26 * pad_env
            l_pad = sub
            r_pad = sub
            for c_idx, m in enumerate(chord_midis):
                hz = _midi_to_hz(m)
                det = 1.0 + (c_idx - 1.5) * 0.0022
                v_l = math.sin(TWO_PI * hz * det * lt) * 0.10
                v_r = math.sin(TWO_PI * hz / det * lt) * 0.10
                l_pad += v_l * pad_env
                r_pad += v_r * pad_env
            idx = (b_start + j) % n
            left[idx] += l_pad
            right[idx] += r_pad

        # Sparse bell motif (2 notes per bar)
        for beat_offset, bell_midi in ((0.0, chord_midis[-1] + 12), (bar_sec * 0.5, chord_midis[1] + 12)):
            m_start = b_start + int(round(beat_offset * SAMPLE_RATE))
            m_len = int(round(bar_sec * 0.45 * SAMPLE_RATE))
            bhz = _midi_to_hz(bell_midi)
            for j in range(m_len):
                lt = j / SAMPLE_RATE
                benv = _env_ad(lt, 0.008, 0.42, bar_sec * 0.45)
                bell = (0.7 * math.sin(TWO_PI * bhz * lt) + 0.3 * math.sin(TWO_PI * bhz * 2.0 * lt)) * benv * 0.18
                idx = (m_start + j) % n
                left[idx] += bell * 0.85
                right[idx] += bell * 1.15

    # Seamless crossfade across 40ms loop seam
    xf = int(SAMPLE_RATE * 0.04)
    for i in range(xf):
        a = i / xf
        left[i] = left[i] * a + left[n - xf + i] * (1.0 - a)
        right[i] = right[i] * a + right[n - xf + i] * (1.0 - a)
    return left, right


SFX_GENERATORS = {
    "pistol_fire.wav": gen_pistol_fire,
    "shotgun_fire.wav": gen_shotgun_fire,
    "rifle_fire.wav": gen_rifle_fire,
    "minigun_fire.wav": gen_minigun_fire,
    "grenade_fire.wav": gen_grenade_fire,
    "chainsaw_loop.wav": gen_chainsaw_loop,
    "reload.wav": gen_reload,
    "explosion.wav": gen_explosion,
    "zombie_groan.wav": gen_zombie_groan,
    "zombie_hit.wav": gen_zombie_hit,
    "zombie_death.wav": gen_zombie_death,
    "player_hit.wav": gen_player_hit,
    "coin_pickup.wav": gen_coin_pickup,
    "medkit_pickup.wav": gen_medkit_pickup,
    "rage_activate.wav": gen_rage_activate,
    "boss_roar.wav": gen_boss_roar,
    "ui_click.wav": gen_ui_click,
}

BGM_GENERATORS = {
    "bgm_combat.wav": gen_bgm_combat,
    "bgm_menu.wav": gen_bgm_menu,
}


def generate_all(project_root: Path, seed: int = 2026) -> list[str]:
    audio_dir = project_root / "assets" / "audio"
    audio_dir.mkdir(parents=True, exist_ok=True)
    rng = random.Random(seed)
    written: list[str] = []

    for filename, fn in SFX_GENERATORS.items():
        out_path = audio_dir / filename
        _write_wav_mono(out_path, fn(rng))
        written.append(str(out_path))

    for filename, fn in BGM_GENERATORS.items():
        out_path = audio_dir / filename
        left, right = fn(rng)
        _write_wav_stereo(out_path, left, right)
        written.append(str(out_path))

    return written


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate procedural SFX and BGM WAV assets.")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="Project root directory (defaults to repository root).",
    )
    parser.add_argument("--seed", type=int, default=2026, help="Deterministic RNG seed.")
    args = parser.parse_args()

    files = generate_all(args.root, seed=args.seed)
    print(f"[audio_generator] generated={len(files)} wav files in {args.root / 'assets' / 'audio'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
