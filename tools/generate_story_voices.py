"""Generate ElevenLabs-style neural Story Mode voice acting via Gemini TTS + bespoke FFmpeg horror mastering.

Produces 25 OGG Vorbis dialogue clips (`assets/audio/dialogue/dlg_ch0X_<beat>_<nn>.ogg`),
updates `assets/audio/audio_manifest.json` deterministically, and validates all outputs
with `ffprobe` and `volumedetect`.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import wave
from dataclasses import dataclass
from pathlib import Path

import edge_tts
from google import genai
from google.genai import types

REPO_ROOT = Path(__file__).resolve().parent.parent
DIALOGUE_DIR = REPO_ROOT / "assets" / "audio" / "dialogue"
MANIFEST_PATH = REPO_ROOT / "assets" / "audio" / "audio_manifest.json"
MODEL_ID = "gemini-2.5-flash-preview-tts"


@dataclass(frozen=True)
class VoiceProfile:
    speaker: str
    voice_name: str
    director_prompt: str
    edge_voice: str
    edge_rate: str
    edge_pitch: str
    filter_complex: str


@dataclass(frozen=True)
class StoryLineSpec:
    clip_id: str
    speaker: str
    text: str


BASE_PRE = (
    "[0:a]aresample=44100,aformat=sample_rates=44100:channel_layouts=mono,"
    "silenceremove=start_periods=1:start_threshold=-45dB,"
    "areverse,silenceremove=start_periods=1:start_threshold=-45dB,areverse[clean];"
)
BASE_POST = ",acompressor=threshold=-16dB:ratio=3:attack=8:release=140,alimiter=limit=-1.0dB,loudnorm=I=-14:TP=-1.0:LRA=9[out]"

VOICE_PROFILES: dict[str, VoiceProfile] = {
    "JOHN GORE": VoiceProfile(
        speaker="JOHN GORE",
        voice_name="Fenrir",
        director_prompt=(
            "Gritty, battle-hardened 80s action hero speaking with urgent intensity, punchy chest resonance, "
            "rough determination, zero theatrical narration."
        ),
        edge_voice="en-US-ChristopherNeural",
        edge_rate="+4%",
        edge_pitch="-8Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]highpass=f=75,equalizer=f=140:t=q:w=1.2:g=2.5,"
            f"equalizer=f=3200:t=q:w=1.4:g=2.0{BASE_POST}"
        ),
    ),
    "MERCHANT": VoiceProfile(
        speaker="MERCHANT",
        voice_name="Puck",
        director_prompt=(
            "Eccentric, sharp-witted, slightly raspy theatrical arms peddler speaking eagerly and urgently "
            "across a haunted battlefield."
        ),
        edge_voice="en-GB-RyanNeural",
        edge_rate="+6%",
        edge_pitch="+2Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]highpass=f=90,equalizer=f=2400:t=q:w=1.4:g=2.5{BASE_POST}"
        ),
    ),
    "BATTLE SANTA": VoiceProfile(
        speaker="BATTLE SANTA",
        voice_name="Umbriel",
        director_prompt=(
            "Booming, jovial-yet-fierce warrior Santa Claus with a heavy baritone belly laugh and commanding grit."
        ),
        edge_voice="en-US-BrianMultilingualNeural",
        edge_rate="-4%",
        edge_pitch="-8Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]highpass=f=65,equalizer=f=110:t=q:w=1.2:g=3.5,"
            f"aecho=0.8:0.7:45:0.12{BASE_POST}"
        ),
    ),
    "UNCLE JERRY": VoiceProfile(
        speaker="UNCLE JERRY",
        voice_name="Gacrux",
        director_prompt=(
            "Gruff, gravelly old desert gunslinger speaking with swagger, dry humor, and cocky toughness."
        ),
        edge_voice="en-US-RogerNeural",
        edge_rate="-2%",
        edge_pitch="-6Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]highpass=f=85,equalizer=f=1800:t=q:w=1.3:g=2.5{BASE_POST}"
        ),
    ),
    "JENNY HUNTER": VoiceProfile(
        speaker="JENNY HUNTER",
        voice_name="Kore",
        director_prompt=(
            "Brave young heroine speaking breathlessly with urgent relief, warmth, and excitement while "
            "spotting a hovering rescue helicopter."
        ),
        edge_voice="en-US-AvaMultilingualNeural",
        edge_rate="+6%",
        edge_pitch="+4Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]highpass=f=110,equalizer=f=4200:t=q:w=1.4:g=2.0{BASE_POST}"
        ),
    ),
    "METUSALEM": VoiceProfile(
        speaker="METUSALEM",
        voice_name="Charon",
        director_prompt=(
            "Ancient immortal undead overlord speaking with chilling, slow, sadistic mockery and hollow menace "
            "from inside an abyssal portal. Terrifying, regal, inhumanly cold."
        ),
        edge_voice="en-US-AndrewMultilingualNeural",
        edge_rate="-16%",
        edge_pitch="-16Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]asplit=2[dry][p];"
            "[p]asetrate=44100*0.817,aresample=44100,atempo=1.224,lowpass=f=2400[sub];"
            "[dry][sub]amix=inputs=2:weights=1.0 0.55:duration=longest:normalize=0,"
            "highpass=f=55,equalizer=f=90:t=q:w=1.2:g=4.5,aecho=0.8:0.75:70|150:0.35|0.22"
            f"{BASE_POST}"
        ),
    ),
    "LUMBERJACK TITAN": VoiceProfile(
        speaker="LUMBERJACK TITAN",
        voice_name="Algenib",
        director_prompt=(
            "Enormous, berserk, blood-hungry giant lumberjack roaring with murderous madness and brutal weight."
        ),
        edge_voice="en-US-GuyNeural",
        edge_rate="-10%",
        edge_pitch="-14Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]asetrate=44100*0.866,aresample=44100,atempo=1.08,"
            "highpass=f=55,equalizer=f=100:t=q:w=1.2:g=5.0,"
            "asoftclip=type=tanh:threshold=0.75,aecho=0.8:0.6:55:0.25"
            f"{BASE_POST}"
        ),
    ),
    "WORMWOLF": VoiceProfile(
        speaker="WORMWOLF",
        voice_name="Rasalgethi",
        director_prompt=(
            "Feral, snarling, rasping spectral graveyard werewolf half-growling every word with predatory hunger "
            "and rattling breath."
        ),
        edge_voice="en-AU-WilliamMultilingualNeural",
        edge_rate="-8%",
        edge_pitch="-12Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]asplit=2[dry][g];"
            "[g]asetrate=44100*0.749,aresample=44100,atempo=1.335,tremolo=f=18:d=0.35[sub];"
            "[dry][sub]amix=inputs=2:weights=1.0 0.50:duration=longest:normalize=0,"
            "highpass=f=60,equalizer=f=115:t=q:w=1.2:g=3.5,aecho=0.8:0.7:40|95:0.30|0.18"
            f"{BASE_POST}"
        ),
    ),
    "WINTER GENERAL": VoiceProfile(
        speaker="WINTER GENERAL",
        voice_name="Orus",
        director_prompt=(
            "Ice-cold, cruel, razor-sharp arctic military tyrant barking threatening orders without a shred of mercy."
        ),
        edge_voice="en-US-TonyNeural",
        edge_rate="-6%",
        edge_pitch="-10Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]asetrate=44100*0.917,aresample=44100,atempo=1.09,"
            "highpass=f=70,equalizer=f=2800:t=q:w=1.3:g=3.0,"
            "flanger=delay=4:depth=1.5:regen=35:speed=0.4,aecho=0.8:0.75:60|130:0.32|0.20"
            f"{BASE_POST}"
        ),
    ),
    "COSSACK GENERAL": VoiceProfile(
        speaker="COSSACK GENERAL",
        voice_name="Schedar",
        director_prompt=(
            "Ferocious, thundering desert warlord screaming battle commands with savage cavalry fury."
        ),
        edge_voice="en-US-SteffanNeural",
        edge_rate="-4%",
        edge_pitch="-10Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]asetrate=44100*0.944,aresample=44100,atempo=1.06,"
            "highpass=f=70,equalizer=f=1200:t=q:w=1.2:g=4.0,"
            "asoftclip=type=tanh:threshold=0.8,aecho=0.8:0.65:110|230:0.30|0.16"
            f"{BASE_POST}"
        ),
    ),
    "FRANKENSTEIN": VoiceProfile(
        speaker="FRANKENSTEIN",
        voice_name="Enceladus",
        director_prompt=(
            "Colossal, stitched-together electric undead abomination bellowing broken words in heavy, agonizing, "
            "monstrous fury."
        ),
        edge_voice="en-US-EricNeural",
        edge_rate="-22%",
        edge_pitch="-18Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]asetrate=44100*0.771,aresample=44100,atempo=1.14,"
            "asplit=2[m][hum_in];"
            "[hum_in]tremolo=f=55:d=0.22[hum];"
            "[m][hum]amix=inputs=2:weights=1.0 0.35:duration=longest:normalize=0,"
            "highpass=f=50,equalizer=f=85:t=q:w=1.2:g=5.0,aecho=0.8:0.8:80|175:0.38|0.25"
            f"{BASE_POST}"
        ),
    ),
    "NECROMANCER LORD": VoiceProfile(
        speaker="NECROMANCER LORD",
        voice_name="Sadachbia",
        director_prompt=(
            "Sinister, hissing, venomous dark sorcerer speaking with twisted ritualistic glee and creepy malice."
        ),
        edge_voice="en-GB-ThomasNeural",
        edge_rate="-10%",
        edge_pitch="-10Hz",
        filter_complex=(
            f"{BASE_PRE}[clean]asplit=3[dry][hi_in][lo_in];"
            "[hi_in]asetrate=44100*1.122,aresample=44100,atempo=0.891,highpass=f=450[hi];"
            "[lo_in]asetrate=44100*0.794,aresample=44100,atempo=1.260,lowpass=f=1800[lo];"
            "[dry][hi][lo]amix=inputs=3:weights=1.0 0.28 0.38:duration=longest:normalize=0,"
            "highpass=f=65,aecho=0.8:0.78:45|115|210:0.34|0.24|0.15"
            f"{BASE_POST}"
        ),
    ),
}

STORY_LINES: list[StoryLineSpec] = [
    StoryLineSpec("dlg_ch01_intro_01", "JOHN GORE", "Hold everything! Metusalem just tore open a rift in the forest and grabbed Jenny!"),
    StoryLineSpec("dlg_ch01_intro_02", "METUSALEM", "Come find us in Hardland, little mortal! My undead legions will bury you before sunset!"),
    StoryLineSpec("dlg_ch01_intro_03", "MERCHANT", "Take the shotgun, lad! Clear this woods and my wagon will follow your trail into Hardland."),
    StoryLineSpec("dlg_ch01_boss_01", "LUMBERJACK TITAN", "Nobody leaves my timberline alive! Fresh meat for the woodchipper!"),
    StoryLineSpec("dlg_ch01_boss_02", "JOHN GORE", "Step aside, firewood—I have a rescue mission to finish!"),
    StoryLineSpec("dlg_ch01_victory_01", "MERCHANT", "Splendid shooting! Metusalem's portal glowed toward the Cursed Graveyard—let's move!"),
    StoryLineSpec("dlg_ch02_intro_01", "JOHN GORE", "Graveyard mist and fresh claw marks... Jenny's scarf was dropped right beside this crypt."),
    StoryLineSpec("dlg_ch02_boss_01", "WORMWOLF", "The earth belongs to the pack! Your bones will rattle in the mud!"),
    StoryLineSpec("dlg_ch02_victory_01", "MERCHANT", "The alpha beast is down! Next tracks head north straight into the blizzard!"),
    StoryLineSpec("dlg_ch03_intro_01", "BATTLE SANTA", "Ho-ho-hold your fire, Gore! Somebody put Metusalem on my extra-naughty list this winter!"),
    StoryLineSpec("dlg_ch03_boss_01", "WINTER GENERAL", "Freeze where you stand! None pass the frost bastion alive!"),
    StoryLineSpec("dlg_ch03_victory_01", "BATTLE SANTA", "Jolly good demolition! Now head south toward the desert caravan before dusk!"),
    StoryLineSpec("dlg_ch04_intro_01", "UNCLE JERRY", "Glad you made it out of that freezer, kiddo! Wait 'til my double-barrel warms up these sands!"),
    StoryLineSpec("dlg_ch04_boss_01", "COSSACK GENERAL", "Sound the bugles! Trample the intruders into desert dust!"),
    StoryLineSpec("dlg_ch04_victory_01", "UNCLE JERRY", "Clean sweep! The abandoned village lies right past that canyon—watch the pit!"),
    StoryLineSpec("dlg_ch05_intro_01", "JOHN GORE", "Look at the town square... something massive just burrowed up from beneath the flagstones!"),
    StoryLineSpec("dlg_ch05_boss_01", "FRANKENSTEIN", "GRRAAAH! LIGHTNING... FLESH... CRUSH!"),
    StoryLineSpec("dlg_ch05_victory_01", "MERCHANT", "Only the Dark Forest stands between us and Metusalem's altar. Stock up and march!"),
    StoryLineSpec("dlg_ch06_intro_01", "JOHN GORE", "Lightning and rain... I can hear Metusalem's chanting just beyond the ancient treeline."),
    StoryLineSpec("dlg_ch06_boss_01", "NECROMANCER LORD", "Master Metusalem's ascension begins tonight! Drink the acid plague, fool!"),
    StoryLineSpec("dlg_ch06_victory_01", "JOHN GORE", "The outer barrier collapsed! Hang on, Jenny—I'm coming straight into the pentagram!"),
    StoryLineSpec("dlg_ch07_intro_01", "METUSALEM", "At last, John Gore! Stand inside my summoning circle and witness the end of Hardland!"),
    StoryLineSpec("dlg_ch07_boss_01", "JOHN GORE", "Let Jenny go RIGHT NOW—or meet my double shotguns and sheep bombs, Metusalem!"),
    StoryLineSpec("dlg_ch07_victory_01", "JENNY HUNTER", "You actually tore through seven hordes for me, John! Look—the rescue chopper is hovering right overhead!"),
    StoryLineSpec("dlg_ch07_victory_02", "JOHN GORE", "Metusalem is finished and Hardland is ours. Grab the rope, Jenny—let's fly home!"),
]


def synthesize_raw_wav(client: genai.Client, line: StoryLineSpec, profile: VoiceProfile, wav_path: Path) -> None:
    prompt = (
        "Read aloud ONLY the exact dialogue inside the quotes below. "
        "Do NOT speak any labels, instructions, or sound effect names. "
        f"Acting direction: {profile.director_prompt}\n"
        f'Dialogue: "{line.text}"'
    )
    cfg = types.GenerateContentConfig(
        response_modalities=["AUDIO"],
        speech_config=types.SpeechConfig(
            voice_config=types.VoiceConfig(
                prebuilt_voice_config=types.PrebuiltVoiceConfig(
                    voice_name=profile.voice_name
                )
            )
        ),
    )

    last_err: Exception | None = None
    for attempt in range(1, 6):
        try:
            resp = client.models.generate_content(
                model=MODEL_ID,
                contents=prompt,
                config=cfg,
            )
            for cand in resp.candidates or []:
                for part in (cand.content.parts if cand.content else []):
                    inline = getattr(part, "inline_data", None)
                    if inline and inline.data:
                        raw = bytes(inline.data)
                        mime = (inline.mime_type or "").lower()
                        if raw[:4] == b"RIFF":
                            wav_path.write_bytes(raw)
                        else:
                            rate = 24000
                            m = re.search(r"rate=(\d+)", mime)
                            if m:
                                rate = int(m.group(1))
                            with wave.open(str(wav_path), "wb") as wf:
                                wf.setnchannels(1)
                                wf.setsampwidth(2)
                                wf.setframerate(rate)
                                wf.writeframes(raw)
                        return
            raise RuntimeError(f"Empty audio payload for {line.clip_id}")
        except Exception as exc:
            last_err = exc
            msg = str(exc)
            if "limit: 0" in msg or "API_KEY_INVALID" in msg or "GenerateRequestsPerDay" in msg:
                raise
            wait_s = min(60.0, 3.0 * (2 ** (attempt - 1)))
            print(f"[RETRY {attempt}/5] {line.clip_id}: {exc.__class__.__name__} -> sleeping {wait_s:.0f}s", flush=True)
            time.sleep(wait_s)
    raise RuntimeError(f"Failed generating {line.clip_id} after retries: {last_err}")


def synthesize_edge_mp3(line: StoryLineSpec, profile: VoiceProfile, out_path: Path) -> None:
    async def _run() -> None:
        comm = edge_tts.Communicate(
            line.text,
            voice=profile.edge_voice,
            rate=profile.edge_rate,
            pitch=profile.edge_pitch,
        )
        await comm.save(str(out_path))

    asyncio.run(_run())


def master_to_ogg(wav_path: Path, ogg_path: Path, profile: VoiceProfile) -> None:
    cmd = [
        "ffmpeg",
        "-y",
        "-i",
        str(wav_path),
        "-filter_complex",
        profile.filter_complex,
        "-map",
        "[out]",
        "-c:a",
        "libvorbis",
        "-q:a",
        "6",
        "-ar",
        "44100",
        str(ogg_path),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"ffmpeg mastering failed for {ogg_path.name}:\n{res.stderr}")


def update_audio_manifest() -> int:
    raw = MANIFEST_PATH.read_text(encoding="utf-8")
    entries = json.loads(raw)
    kept = [e for e in entries if not str(e.get("id", "")).startswith("dlg_") and e.get("kind") != "dialogue"]
    for spec in sorted(STORY_LINES, key=lambda s: s.clip_id):
        kept.append(
            {
                "id": spec.clip_id,
                "path": f"assets/audio/dialogue/{spec.clip_id}.ogg",
                "kind": "dialogue",
            }
        )
    MANIFEST_PATH.write_text(json.dumps(kept, indent=2) + "\n", encoding="utf-8")
    return len(kept)


def validate_ogg_outputs() -> None:
    for spec in STORY_LINES:
        ogg_path = DIALOGUE_DIR / f"{spec.clip_id}.ogg"
        if not ogg_path.is_file():
            raise FileNotFoundError(f"Missing dialogue file: {ogg_path}")
        probe = subprocess.run(
            [
                "ffprobe",
                "-v",
                "error",
                "-select_streams",
                "a:0",
                "-show_entries",
                "stream=codec_name:format=duration",
                "-of",
                "json",
                str(ogg_path),
            ],
            capture_output=True,
            text=True,
            check=True,
        )
        info = json.loads(probe.stdout)
        streams = info.get("streams", [])
        if not streams or streams[0].get("codec_name") != "vorbis":
            raise RuntimeError(f"Invalid Vorbis stream in {ogg_path.name}: {info}")
        dur = float(info["format"]["duration"])
        if dur < 1.2:
            raise RuntimeError(f"Suspiciously short audio ({dur:.2f}s) for {ogg_path.name}")

        vol = subprocess.run(
            ["ffmpeg", "-i", str(ogg_path), "-af", "volumedetect", "-f", "null", "-"],
            capture_output=True,
            text=True,
            check=True,
        )
        m = re.search(r"mean_volume:\s*([-\d.]+)\s*dB", vol.stderr)
        mean_db = float(m.group(1)) if m else -99.0
        if mean_db <= -35.0:
            raise RuntimeError(f"Audio too quiet ({mean_db:.1f} dB) in {ogg_path.name}")
        print(f"VERIFIED {ogg_path.name:<24} speaker={spec.speaker:<18} dur={dur:.2f}s mean={mean_db:.1f}dB", flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate neural Story Mode voices")
    parser.add_argument("--force", action="store_true", help="Regenerate existing dialogue .ogg files")
    parser.add_argument("--validate-only", action="store_true", help="Only validate existing outputs")
    parser.add_argument(
        "--backend",
        choices=("auto", "gemini", "edge"),
        default="auto",
        help="TTS backend: auto (Gemini with edge-tts fallback on 429), gemini, or edge",
    )
    args = parser.parse_args()

    DIALOGUE_DIR.mkdir(parents=True, exist_ok=True)
    if not args.validate_only:
        use_edge = args.backend == "edge"
        client = None
        if not use_edge:
            if not os.environ.get("GEMINI_API_KEY"):
                if args.backend == "gemini":
                    raise RuntimeError("GEMINI_API_KEY environment variable is not set")
                use_edge = True
            else:
                client = genai.Client()

        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)
            for idx, spec in enumerate(STORY_LINES, start=1):
                profile = VOICE_PROFILES[spec.speaker]
                ogg_path = DIALOGUE_DIR / f"{spec.clip_id}.ogg"
                if ogg_path.is_file() and ogg_path.stat().st_size > 4096 and not args.force:
                    print(f"[{idx:02d}/25] SKIP existing {ogg_path.name}", flush=True)
                    continue
                if use_edge:
                    src_path = tmp / f"{spec.clip_id}.mp3"
                    print(f"[{idx:02d}/25] EDGE {spec.clip_id} ({spec.speaker} -> {profile.edge_voice})...", flush=True)
                    synthesize_edge_mp3(spec, profile, src_path)
                else:
                    src_path = tmp / f"{spec.clip_id}.wav"
                    print(f"[{idx:02d}/25] TTS {spec.clip_id} ({spec.speaker} -> {profile.voice_name})...", flush=True)
                    try:
                        synthesize_raw_wav(client, spec, profile, src_path)
                        time.sleep(2.5)
                    except Exception as exc:
                        if args.backend == "auto" and ("429" in str(exc) or "RESOURCE_EXHAUSTED" in str(exc)):
                            print(f"[FALLBACK] Gemini quota reached -> switching to edge-tts for remaining clips", flush=True)
                            use_edge = True
                            src_path = tmp / f"{spec.clip_id}.mp3"
                            synthesize_edge_mp3(spec, profile, src_path)
                        else:
                            raise
                master_to_ogg(src_path, ogg_path, profile)
                print(f"        OK {ogg_path.name} ({ogg_path.stat().st_size / 1024:.1f} KB)", flush=True)

    total_entries = update_audio_manifest()
    validate_ogg_outputs()
    print(f"ALL_25_STORY_VOICES_READY manifest_entries={total_entries}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
