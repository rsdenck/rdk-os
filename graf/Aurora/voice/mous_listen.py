#!/usr/bin/env python3
# MOUS | escuta continua + transcricao offline (Vosk) | RDK OS Aurora
import os, sys, json, math, struct, subprocess, threading

MODEL = os.environ.get("RDK_AURORA_MODEL",
                       os.path.expanduser("~/.local/share/rdk-aurora/model"))

def out(line):
    try:
        sys.stdout.write(line + "\n")
        sys.stdout.flush()
    except Exception:
        pass

try:
    from vosk import Model, KaldiRecognizer, SetLogLevel
    SetLogLevel(-1)
    model = Model(MODEL)
    rec = KaldiRecognizer(model, 16000)
except Exception as e:
    out("ERROR " + str(e))
    sys.exit(2)

armed = False
need_reset = False

def reader():
    global armed, need_reset
    for line in sys.stdin:
        c = line.strip().upper()
        if c == "ARM":
            armed = True
            need_reset = True
            out("STATE ouvindo")
        elif c == "DISARM":
            armed = False
            out("STATE repouso")
        elif c == "QUIT":
            os._exit(0)

threading.Thread(target=reader, daemon=True).start()

cmd = os.environ.get("RDK_AURORA_CAPTURE",
                     "parecord --raw --format=s16le --rate=16000 --channels=1")
try:
    proc = subprocess.Popen(cmd.split(), stdout=subprocess.PIPE,
                            stderr=subprocess.DEVNULL, bufsize=0)
except Exception as e:
    out("ERROR " + str(e))
    sys.exit(3)

out("READY")

while True:
    data = proc.stdout.read(3200)
    if not data:
        out("ERROR captura encerrada")
        break
    if armed and need_reset:
        try:
            rec.Reset()
        except Exception:
            pass
        need_reset = False
    if armed:
        if rec.AcceptWaveform(data):
            txt = json.loads(rec.Result()).get("text", "").strip()
            if txt:
                out("TEXT " + txt)
                armed = False
                out("STATE repouso")
        else:
            part = json.loads(rec.PartialResult()).get("partial", "").strip()
            if part:
                out("PART " + part)
    n = len(data) // 2
    if n:
        vals = struct.unpack("<%dh" % n, data)
        rms = math.sqrt(sum(v * v for v in vals) / n) / 32768.0
        out("LEVEL %.3f" % min(1.0, rms * 4.0))
