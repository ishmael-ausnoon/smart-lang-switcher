# -*- coding: utf-8 -*-
"""
Smart Lang Switcher v2.1 — Zero-Switch + Pre-Screen Shield Edition (TH <-> EN)
================================================================================
แนวคิดหลัก:
    "ไม่ต้องแตะปุ่มเปลี่ยนภาษาอีกต่อไป — อยากพิมพ์ก็พิมพ์ได้เลย"
    ระบบจะปล่อยให้พิมพ์ไปเล็กน้อยจนมั่นใจจากทั้งไวยากรณ์ไทย, โครงสร้างคำอังกฤษ,
    คลังคำศัพท์ และบริบทคำก่อนหน้า แล้วจึงแก้คำและสลับภาษาให้ทันทีในคำสั่งเดียว
    พร้อมคิวกันตัวอักษรตกหล่นขณะสลับภาษา เพื่อให้พิมพ์ไหลลื่นต่อเนื่องไม่สะดุด

ฟีเจอร์ใหม่ใน v2.1 — Pre-Screen Sensitive Shield (เกราะกันคำอายก่อนขึ้นจอ):
    แก้ปัญหาคลาสสิก เช่น พิมพ์ super/support/submit/sudo ติดแป้นไทยแล้วขึ้น "หี"
    หรือพิมพ์ select/send/server/search/set ติดแป้นไทยแล้วขึ้น "หำ"
    โดยกักตัวอักษรที่ 2 (ี / ำ) ไว้ใน RAM *ก่อน* ที่ Windows จะวาดขึ้นจอ:
      - บนจอ/โปรเจกเตอร์จะเห็นแค่ "ห" (ไม่เคยเห็นคำต้องห้ามแม้แต่เฟรมเดียว!)
      - ถ้าตัวถัดไปไม่ใช่คำไทยที่ถูกต้อง (เช่น p, l, r, t, a, m, n, b...)
        ระบบจะลบ "ห" แล้วแทนด้วย "sup" / "sel" / "ser" ... พร้อมสลับเป็น EN ทันที
      - ถ้าตัวถัดไปเป็นคำไทยที่ถูกต้องจริง (เช่น บ สำหรับ "หีบ") ระบบจะปล่อย "ีบ" ให้พิมพ์ต่อได้เนียน ๆ
      - ใน Mini OSD และประวัติการใช้งาน จะปิดบังคำต้องห้ามให้อัตโนมัติ (ไม่เผลอโชว์คำหยาบบนจอซ้ำ!)

จุดเด่นที่นำมาผสานจากโปรเจกต์ Open-Source:
1. [จาก k-affan-th/RightType]
   - Atomic SendInput (KEYEVENTF_UNICODE) แทนที่ทีเดียวไม่เกิด ggg... / ตกหล่นใน Word
   - กด Shift+Backspace เพื่อ Undo คำที่เพิ่งแก้อัตโนมัติ (+ จำไว้ไม่แก้คำเดิมซ้ำในรอบนั้น)
     หรือกดซ้ำเพื่อบังคับสลับคำก่อนหน้าได้สูงสุด 8 คำ
   - กฎแยกตามแอป (Per-App Rules) และคืนชีพ Hook อัตโนมัติหลังเครื่อง Sleep/Resume
   - ไม่ออกเน็ต ไม่บันทึกสิ่งที่พิมพ์ลงดิสก์ (Privacy-First)
2. [จาก chillx2/pimpid]
   - Mini OSD แบบไม่แย่งโฟกัส (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT) แสดงสถานะสั้นๆ
   - Smart Guards: ข้าม Terminal/Password Manager, ข้ามเกมเต็มจอ (Fullscreen),
     ข้ามตัวแปรโค้ด (snake_case, camelCase ที่ถูกต้อง, URL, อีเมล, Path),
     และ Barcode/Macro Burst Guard (กันเครื่องสแกนบาร์โค้ดรหัสพัสดุ)
   - รองรับการวางพจนานุกรมขนาดใหญ่ภายนอก (เช่น PyThaiNLP words_th.txt 60,000+ คำ)
     ในโฟลเดอร์ ~/.smart_lang_switcher/ พร้อมคำศัพท์ส่วนตัว user_th.txt / user_en.txt
3. [จาก kittipongint/cursor-lingo]
   - ตัวเลือกให้ Mini OSD ลอยใกล้เคอร์เซอร์ (Caret) หรือมุมขวาล่างแบบเนียนตา
4. [จาก kertser/KeyboardSwitcher]
   - Per-Window Language Memory จำภาษาแยกตามหน้าต่างเมื่อสลับแอปไปมา
5. [จาก stokrattt/EN-UA_Switcher & RightLang]
   - ชุดทดสอบความแม่นยำอัตโนมัติ (Built-in Benchmark) + จำลองการพิมพ์ทีละตัวอักษร
   - กด Shift+CapsLock เพื่อสลับภาษาข้อความที่ลากคลุมดำไว้

ผู้พัฒนา:
    นายอิสมาแอล อุสนุน

วิธีรันบน Windows:
    python smart_lang_switcher_v2_1_pre_screen_shield.py
(ไม่ต้องติดตั้งแพ็กเกจ pip เสริม ใช้ Python Standard Library ล้วน)
"""

from __future__ import annotations

import ctypes
import json
import os
import queue
import re
import subprocess
import sys
import threading
import time
from dataclasses import asdict, dataclass, field
from pathlib import Path
from typing import Dict, List, Optional, Set, Tuple

import tkinter as tk
from tkinter import ttk

IS_WINDOWS = sys.platform == "win32"

APP_NAME = "Smart Lang Switcher"
APP_VERSION = "2.1"
APP_AUTHOR = "นายอิสมาแอล อุสนุน"
APP_ORG = ""

if IS_WINDOWS:
    from ctypes import wintypes

    try:
        import winsound
    except ImportError:
        winsound = None
else:
    winsound = None


# ==============================================================================
# ส่วนที่ 1: แผนที่แป้นพิมพ์ US QWERTY <-> Thai Kedmanee (Bijective 100%)
# ==============================================================================

VK_BACK = 0x08
VK_TAB = 0x09
VK_RETURN = 0x0D
VK_SHIFT = 0x10
VK_CONTROL = 0x11
VK_MENU = 0x12
VK_PAUSE = 0x13
VK_CAPITAL = 0x14
VK_ESCAPE = 0x1B
VK_SPACE = 0x20
VK_PRIOR = 0x21
VK_NEXT = 0x22
VK_END = 0x23
VK_HOME = 0x24
VK_LEFT = 0x25
VK_UP = 0x26
VK_RIGHT = 0x27
VK_DOWN = 0x28
VK_DELETE = 0x2E
VK_C = 0x43
VK_V = 0x56
VK_LWIN = 0x5B
VK_RWIN = 0x5C
VK_F8 = 0x77
VK_F9 = 0x78
VK_F10 = 0x79
VK_LSHIFT = 0xA0
VK_RSHIFT = 0xA1
VK_LCONTROL = 0xA2
VK_RCONTROL = 0xA3
VK_LMENU = 0xA4
VK_RMENU = 0xA5
VK_OEM_3 = 0xC0

# vkCode -> (en_unshifted, en_shifted, th_unshifted, th_shifted)
VK_KEYMAP: Dict[int, Tuple[str, str, str, str]] = {
    0xC0: ("`", "~", "_", "%"),
    0x31: ("1", "!", "ๅ", "+"),
    0x32: ("2", "@", "/", "๑"),
    0x33: ("3", "#", "-", "๒"),
    0x34: ("4", "$", "ภ", "๓"),
    0x35: ("5", "%", "ถ", "๔"),
    0x36: ("6", "^", "ุ", "ู"),
    0x37: ("7", "&", "ึ", "฿"),
    0x38: ("8", "*", "ค", "๕"),
    0x39: ("9", "(", "ต", "๖"),
    0x30: ("0", ")", "จ", "๗"),
    0xBD: ("-", "_", "ข", "๘"),
    0xBB: ("=", "+", "ช", "๙"),
    0x51: ("q", "Q", "ๆ", "๐"),
    0x57: ("w", "W", "ไ", '"'),
    0x45: ("e", "E", "ำ", "ฎ"),
    0x52: ("r", "R", "พ", "ฑ"),
    0x54: ("t", "T", "ะ", "ธ"),
    0x59: ("y", "Y", "ั", "ํ"),
    0x55: ("u", "U", "ี", "๊"),
    0x49: ("i", "I", "ร", "ณ"),
    0x4F: ("o", "O", "น", "ฯ"),
    0x50: ("p", "P", "ย", "ญ"),
    0xDB: ("[", "{", "บ", "ฐ"),
    0xDD: ("]", "}", "ล", ","),
    0xDC: ("\\", "|", "ฃ", "ฅ"),
    0x41: ("a", "A", "ฟ", "ฤ"),
    0x53: ("s", "S", "ห", "ฆ"),
    0x44: ("d", "D", "ก", "ฏ"),
    0x46: ("f", "F", "ด", "โ"),
    0x47: ("g", "G", "เ", "ฌ"),
    0x48: ("h", "H", "้", "็"),
    0x4A: ("j", "J", "่", "๋"),
    0x4B: ("k", "K", "า", "ษ"),
    0x4C: ("l", "L", "ส", "ศ"),
    0xBA: (";", ":", "ว", "ซ"),
    0xDE: ("'", '"', "ง", "."),
    0x5A: ("z", "Z", "ผ", "("),
    0x58: ("x", "X", "ป", ")"),
    0x43: ("c", "C", "แ", "ฉ"),
    0x56: ("v", "V", "อ", "ฮ"),
    0x42: ("b", "B", "ิ", "ฺ"),
    0x4E: ("n", "N", "ื", "์"),
    0x4D: ("m", "M", "ท", "?"),
    0xBC: (",", "<", "ม", "ฒ"),
    0xBE: (".", ">", "ใ", "ฬ"),
    0xBF: ("/", "?", "ฝ", "ฦ"),
}

EN_CHAR_TO_TH: Dict[str, str] = {}
TH_CHAR_TO_EN: Dict[str, str] = {}
for _vk, (_eu, _es, _tu, _ts) in VK_KEYMAP.items():
    EN_CHAR_TO_TH.setdefault(_eu, _tu)
    EN_CHAR_TO_TH.setdefault(_es, _ts)
    TH_CHAR_TO_EN.setdefault(_tu, _eu)
    TH_CHAR_TO_EN.setdefault(_ts, _es)

# ลดความกำกวมสำหรับโหมดแปลงข้อความ (Sandbox & Clipboard)
EN_CHAR_TO_TH["%"] = "๔"
EN_CHAR_TO_TH['"'] = "."
EN_CHAR_TO_TH["_"] = "๘"
EN_CHAR_TO_TH["+"] = "๙"
TH_CHAR_TO_EN['"'] = "W"
TH_CHAR_TO_EN["("] = "Z"
TH_CHAR_TO_EN[")"] = "X"
TH_CHAR_TO_EN[","] = "}"
TH_CHAR_TO_EN["."] = '"'
TH_CHAR_TO_EN["?"] = "M"
TH_CHAR_TO_EN["-"] = "3"
TH_CHAR_TO_EN["/"] = "2"


@dataclass
class KeyStroke:
    vk_code: int
    shift: bool
    caps: bool

    def to_en(self) -> str:
        eu, es, _, _ = VK_KEYMAP[self.vk_code]
        if 0x41 <= self.vk_code <= 0x5A:
            return es if (self.shift ^ self.caps) else eu
        return es if self.shift else eu

    def to_th(self) -> str:
        _, _, tu, ts = VK_KEYMAP[self.vk_code]
        return ts if self.shift else tu


def convert_strokes(strokes: List[KeyStroke], target_lang: str) -> str:
    if target_lang == "th":
        return "".join(s.to_th() for s in strokes)
    return "".join(s.to_en() for s in strokes)


def convert_text_pair(text: str, source_lang: str) -> Tuple[str, str]:
    """คืนค่า (en_text, th_text) จากข้อความดิบ"""
    if source_lang == "en":
        return text, "".join(EN_CHAR_TO_TH.get(ch, ch) for ch in text)
    return "".join(TH_CHAR_TO_EN.get(ch, ch) for ch in text), text


def convert_selection_text(text: str) -> Tuple[str, str]:
    """สลับภาษาข้อความที่คลุมดำ (ตรวจสัดส่วนอักษรไทย vs อังกฤษอัตโนมัติ) -> (converted, target_lang)"""
    th_count = sum(1 for c in text if "\u0E00" <= c <= "\u0E7F")
    en_count = sum(1 for c in text if ("a" <= c <= "z") or ("A" <= c <= "Z"))
    if th_count > en_count:
        return "".join(TH_CHAR_TO_EN.get(ch, ch) for ch in text), "en"
    return "".join(EN_CHAR_TO_TH.get(ch, ch) for ch in text), "th"


# ==============================================================================
# ส่วนที่ 2: ข้อมูลภาษาศาสตร์, คลังคำศัพท์ และตัวโหลดพจนานุกรมภายนอก
# ==============================================================================

TH_CONSONANTS = set("กขฃคฅฆงจฉชซฌญฎฏฐฑฒณดตถทธนบปผฝพฟภมยรลวศษสหฬอฮ")
TH_LEADING_VOWELS = set("เแโใไ")
TH_UPPER_LOWER_VOWELS = set("ัิีึืุู็")
TH_TONE_MARKS = set("่้๊๋")
TH_COMBINING = TH_UPPER_LOWER_VOWELS | TH_TONE_MARKS | {"์", "ํ", "ฺ"}
TH_SPECIAL_FOLLOW_BAD = set("ัิีึืุู็่้๊๋์ํฺะาำๆฯ")
TH_RARE_CHARS = set("ฃฅฦฺํฯฌฆฏฎฐฑฒฬ")
TH_DIGITS = set("๐๑๒๓๔๕๖๗๘๙")
TH_ALL_LETTERS = (
    TH_CONSONANTS | TH_LEADING_VOWELS | TH_COMBINING | {"ะ", "า", "ำ", "ๅ", "ๆ", "ฯ", "ฤ", "ฦ"}
)

EN_VOWELS = set("aeiouyAEIOUY")
EN_LETTERS = set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ")

# คำสั้นที่ทับซ้อนกันจริงระหว่างไทยกับอังกฤษ (ห้ามรีบเดาสลับกลางอากาศ)
TH_EN_COLLISIONS: Set[str] = {
    "me", "so", "do", "go", "if", "it", "is", "to", "or", "up", "my", "am",
    "cat", "man", "he", "in", "on", "no", "we", "be", "an", "as", "at", "of",
}

EN_BAD_INITIALS: Set[str] = {
    "iy", "dl", "dk", "dy", "df", "dv", "dg", "fx", "fh", "fj", "fk", "fm", "fn",
    "fv", "fw", "fy", "gx", "gj", "gk", "gv", "gw", "hg", "hj", "hk", "hl", "hm",
    "hn", "hp", "hv", "hw", "hx", "jf", "jg", "jh", "jk", "jl", "jm", "jn", "jp",
    "jt", "jv", "jw", "jx", "jy", "kd", "kf", "kg", "kj", "kk", "km", "kp", "kt",
    "kv", "kw", "kx", "ky", "lb", "lc", "ld", "lf", "lg", "lh", "lj", "lk", "ll",
    "lm", "ln", "lp", "lq", "lr", "ls", "lt", "lv", "lw", "lx", "lz", "mf", "mg",
    "mh", "mj", "mk", "ml", "mn", "mp", "mq", "mt", "mv", "mw", "mx", "mz", "nf",
    "ng", "nh", "nj", "nk", "nl", "nm", "nn", "np", "nq", "nr", "ns", "nt", "nv",
    "nw", "nx", "nz", "pd", "pf", "pg", "pj", "pk", "pm", "pn", "pq", "pv", "pw",
    "px", "qd", "qf", "qg", "qh", "qj", "qk", "ql", "qm", "qn", "qp", "qr", "qs",
    "qt", "qv", "qw", "qx", "qy", "qz", "rb", "rc", "rd", "rf", "rg", "rj", "rk",
    "rl", "rm", "rn", "rp", "rq", "rr", "rs", "rt", "rv", "rw", "rx", "ry", "rz",
    "sd", "sf", "sg", "sj", "sr", "sv", "sx", "sz", "td", "tf", "tg", "tj", "tk",
    "tl", "tn", "tp", "tq", "tv", "tx", "tz", "vb", "vc", "vd", "vf", "vg", "vh",
    "vj", "vk", "vl", "vm", "vn", "vp", "vq", "vr", "vs", "vt", "vv", "vw", "vx",
    "vy", "vz", "wb", "wc", "wd", "wf", "wg", "wj", "wk", "wl", "wm", "wn", "wp",
    "wq", "wt", "wv", "wx", "wz", "xb", "xc", "xd", "xf", "xg", "xh", "xj", "xk",
    "xl", "xm", "xn", "xp", "xq", "xr", "xs", "xt", "xv", "xw", "xx", "xz", "yb",
    "yc", "yd", "yf", "yg", "yh", "yj", "yk", "yl", "ym", "yn", "yp", "yq", "yr",
    "ys", "yt", "yv", "yw", "yx", "yz", "zb", "zc", "zd", "zf", "zg", "zh", "zj",
    "zk", "zl", "zm", "zn", "zp", "zq", "zr", "zs", "zt", "zv", "zw", "zx", "zy",
    "zz", "bd", "bf", "bg", "bh", "bj", "bk", "bm", "bn", "bp", "bq", "bt", "bv",
    "bw", "bx", "bz", "cb", "cd", "cf", "cg", "cj", "ck", "cm", "cn", "cp", "cq",
    "cs", "ct", "cv", "cw", "cx", "cz", "db", "dc", "dd", "dh", "dj", "dm", "dn",
    "dp", "dq", "dt", "dx", "dz", "fb", "fc", "fd", "fg", "fp", "fq", "fs", "ft",
    "fz", "gb", "gc", "gd", "gf", "gg", "gp", "gq", "gs", "gt", "gz", "hb", "hc",
    "hd", "hf", "hh", "hs", "ht", "hz", "jb", "jc", "jd", "jj", "js", "jz",
}

EN_COMMON_BIGRAMS: Set[str] = {
    "th", "he", "in", "er", "an", "re", "on", "at", "en", "nd", "ti", "es", "or",
    "te", "of", "ed", "is", "it", "al", "ar", "st", "to", "nt", "ng", "se", "ha",
    "as", "ou", "io", "le", "ve", "co", "me", "de", "hi", "ri", "ro", "ic", "ne",
    "ea", "ra", "ce", "li", "ch", "ll", "be", "ma", "si", "om", "ur", "ca", "el",
    "ta", "la", "ns", "di", "fo", "ho", "pe", "ec", "pr", "no", "ct", "us", "ac",
    "ot", "il", "tr", "ly", "nc", "et", "ut", "ss", "so", "rs", "un", "lo", "wa",
    "ge", "ie", "wh", "ee", "wi", "em", "ad", "ol", "rt", "po", "we", "na", "ul",
    "ni", "ts", "mo", "ow", "pa", "im", "mi", "ai", "sh", "ir", "su", "id", "os",
    "iv", "ia", "am", "fi", "ci", "vi", "pl", "ig", "tu", "ev", "ld", "ry", "mp",
    "fe", "bl", "ab", "gh", "ty", "op", "wo", "sa", "ay", "ex", "ke", "fr", "oo",
    "av", "ag", "if", "ap", "gr", "od", "bo", "sp", "rd", "do", "uc", "bu", "ei",
    "ov", "by", "rm", "ep", "tt", "oc", "fa", "ef", "cu", "rn", "sc", "gi", "da",
    "yo", "cr", "cl", "du", "ga", "qu", "ue", "ck", "ph", "wr", "kn", "sw", "sk",
    "sm", "sn", "tw", "dr", "br", "fl", "gl", "sl", "gu", "ru", "py", "up", "ba",
    "va", "za", "xe", "ox", "eq", "aw", "ew", "ib", "ob", "ub", "lu", "mu", "nu",
    "pu", "fu", "hu", "ku", "yu", "bi", "pi", "ki", "ju", "jo", "ja", "je", "go",
    "my", "sy", "cy", "dy", "ok", "ip", "pt", "ft", "lt", "gt", "wn",
}

EN_BAD_BIGRAMS: Set[str] = {
    "vx", "vw", "vq", "vj", "vk", "vf", "vg", "vm", "vp", "vt", "vz", "vb",
    "qx", "qz", "qj", "qk", "qv", "qw", "qy", "qf", "qg", "qh", "qd", "qb",
    "xj", "xk", "xz", "xq", "xv", "xf", "xg", "xm", "xd", "xb", "jx", "jz",
    "jq", "jk", "jf", "jg", "jv", "jw", "jy", "jc", "jb", "jm", "jp", "jt",
    "zx", "zj", "zq", "zv", "zf", "zg", "zk", "zm", "zp", "zt", "zd", "zb",
    "wx", "wq", "wj", "wv", "wz", "wf", "wg", "wy", "wp", "hx", "hz", "hq",
    "hj", "hv", "hk", "hg", "hd", "hf", "hb", "fk", "fg", "fj", "fq", "fv",
    "fw", "fx", "fz", "fp", "fm", "fn", "fd", "gx", "gz", "gq", "gj", "gv",
    "gw", "gf", "gk", "dx", "dz", "dq", "dj", "dk", "df", "dg", "dv", "dp",
    "bx", "bz", "bq", "bj", "bk", "bf", "bg", "bv", "bw", "kx", "kz", "kq",
    "kj", "kv", "kf", "kg", "kd", "kb", "km", "kp", "px", "pz", "pq", "pj",
    "pv", "pf", "pg", "pd", "pb", "mx", "mz", "mq", "mj", "mv", "mf", "mg",
    "mw", "cx", "cz", "cq", "cj", "cv", "cw", "cf", "cg", "cb", "cd", "sx",
    "sz", "sq", "sj", "sv", "sf", "sg", "sd", "tx", "tz", "tq", "tj", "tv",
    "tf", "tg", "td", "iy", "oy", "uy", "ii", "uu", "aa", "yy",
    "dl", "yh", "yf", "yd", "yl", "yk", "yp", "yr", "yt", "yc", "yb", "ym",
}

DEFAULT_EN_WORDS: Set[str] = {
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "i", "it", "for",
    "not", "on", "with", "he", "as", "you", "do", "at", "this", "but", "his", "by",
    "from", "they", "we", "say", "her", "she", "or", "an", "will", "my", "one",
    "all", "would", "there", "their", "what", "so", "up", "out", "if", "about",
    "who", "get", "which", "go", "me", "when", "make", "can", "like", "time", "no",
    "just", "him", "know", "take", "people", "into", "year", "your", "good", "some",
    "could", "them", "see", "other", "than", "then", "now", "look", "only", "come",
    "its", "over", "think", "also", "back", "after", "use", "two", "how", "our",
    "work", "first", "well", "way", "even", "new", "want", "because", "any", "these",
    "give", "day", "most", "us", "hello", "hi", "hey", "world", "sorry", "thanks",
    "thank", "please", "yes", "yeah", "ok", "okay", "sure", "fine", "great", "nice",
    "cool", "awesome", "love", "hate", "need", "help", "call", "meet", "send", "sent",
    "read", "write", "type", "typing", "check", "test", "testing", "open", "close",
    "start", "stop", "run", "running", "save", "saved", "load", "delete", "remove",
    "edit", "update", "create", "build", "fix", "fixed", "bug", "error", "return",
    "code", "coding", "file", "files", "folder", "app", "apps", "program", "system",
    "windows", "window", "mac", "linux", "pc", "laptop", "screen", "mouse", "key",
    "keyboard", "language", "thai", "english", "switch", "auto", "default", "mode",
    "settings", "setting", "config", "data", "info", "list", "menu", "home", "page",
    "web", "site", "link", "url", "http", "https", "www", "com", "org", "net",
    "google", "youtube", "facebook", "line", "discord", "slack", "teams", "zoom",
    "chrome", "edge", "firefox", "excel", "word", "mail", "email", "gmail", "chat",
    "message", "text", "post", "share", "download", "upload", "install", "login",
    "logout", "password", "user", "admin", "account", "search", "find", "done",
    "wait", "later", "today", "tomorrow", "yesterday", "morning", "afternoon",
    "evening", "night", "week", "month", "next", "last", "very", "much", "more",
    "less", "many", "best", "better", "bad", "wrong", "right", "true", "false",
    "maybe", "always", "never", "still", "already", "again", "here", "office",
    "room", "car", "food", "eat", "drink", "water", "coffee", "tea", "sleep", "play",
    "game", "games", "music", "video", "photo", "image", "price", "buy", "sell",
    "pay", "bank", "money", "order", "shop", "team", "boss", "project", "report",
    "task", "plan", "meeting", "review", "submit", "confirm", "cancel", "reset",
    "clear", "copy", "paste", "cut", "undo", "redo", "print", "view", "show", "hide",
    "add", "click", "press", "enter", "space", "python", "java", "script", "html",
    "css", "json", "sql", "api", "server", "client", "local", "cloud", "git",
    "github", "commit", "push", "pull", "branch", "deploy", "debug", "table",
    "chart", "graph", "color", "font", "size", "width", "height", "style", "theme",
    "dark", "light", "name", "title", "status", "active", "pause", "ready", "version",
    "format", "export", "import", "change", "changed", "move", "moved", "keep",
    "left", "down", "top", "bottom", "inside", "outside", "before", "during",
    "while", "where", "why", "feeling", "happy", "sad", "tired", "busy", "free",
    "late", "early", "fast", "slow", "easy", "hard", "long", "short", "big", "small",
    "high", "low", "hot", "cold", "friend", "friends", "family", "dear", "bro",
    "sis", "guys", "everyone", "welcome", "goodbye", "bye", "cheers", "congrats",
    "class", "def", "const", "let", "var", "async", "await", "function", "value",
    "result", "index", "count", "item", "items", "cat", "dog", "man", "woman",
    "variable", "object", "string", "number", "array", "warning", "token",
    "rust", "cargo", "release", "issue", "repo", "merge", "port",
    "correct", "layout", "smart", "smooth", "focus",
    # คำยอดฮิตที่ขึ้นต้นด้วย su (หี) / se (หำ) และคำสายทำงาน/เขียนโค้ด
    "super", "select", "support", "summary", "success", "sudo", "sub", "sum",
    "sun", "surface", "subscribe", "subject", "service", "session", "self",
    "set", "setup", "second", "secret", "security", "section", "seller", "season",
    "senior", "sense", "serial", "seen", "seed", "seek", "single", "simple",
    "source", "socket", "schema", "sample", "syntax", "scroll", "struct",
    "supabase", "submit", "selector", "selected", "superuser", "substring",
}

DEFAULT_TH_WORDS: Set[str] = {
    "สวัสดี", "ขอบคุณ", "ขอโทษ", "ครับ", "ค่ะ", "คะ", "จ้า", "จ๊ะ", "นะ", "เนาะ",
    "นะครับ", "นะคะ", "ได้", "ไม่ได้", "ไม่", "ใช่", "ไม่ใช่", "เป็น", "อยู่", "มี",
    "ไม่มี", "ที่", "และ", "กับ", "ของ", "ใน", "นอก", "ให้", "จะ", "แล้ว", "ก็", "มา",
    "ไป", "ทำ", "อะไร", "ทำไม", "ไหน", "ใคร", "เมื่อไหร่", "เท่าไหร่", "ยังไง", "อย่างไร",
    "นี้", "นั้น", "โน้น", "นี่", "นั่น", "โน่น", "ตอน", "วันนี้", "พรุ่งนี้", "เมื่อวาน",
    "วัน", "เดือน", "ปี", "เวลา", "คน", "งาน", "บ้าน", "ห้อง", "เงิน", "ซื้อ", "ขาย",
    "จ่าย", "โอน", "ราคา", "บาท", "กิน", "ข้าว", "น้ำ", "กาแฟ", "นอน", "ตื่น", "พัก",
    "รัก", "คิด", "ถึง", "คิดถึง", "เพื่อน", "พี่", "น้อง", "พ่อ", "แม่", "แฟน", "ลูก",
    "เรา", "ฉัน", "ผม", "หนู", "คุณ", "เขา", "เธอ", "มัน", "พวกเรา", "ดี", "สวย",
    "หล่อ", "น่ารัก", "เก่ง", "มาก", "น้อย", "จริง", "จริงๆ", "โอเค", "ได้เลย", "เลย",
    "ส่ง", "รับ", "ไฟล์", "เปิด", "ปิด", "ลืม", "สลับ", "ภาษา", "พิมพ์", "พิม", "ผิด",
    "ถูก", "แก้", "แก้ไข", "ช่วย", "ด้วย", "หน่อย", "เดี๋ยว", "แป๊บ", "รอ", "กำลัง",
    "ทดสอบ", "ลอง", "ดู", "เช็ค", "ตรวจ", "ข้อความ", "เขียน", "อ่าน", "รู้", "รู้เรื่อง",
    "เหมือน", "เดิม", "ก่อน", "หลัง", "กัน", "สุด", "ยอด", "สุดยอด", "ถ้า", "แต่",
    "เพราะ", "หรือ", "เพื่อ", "จาก", "ตาม", "กว่า", "ต้อง", "ควร", "อยาก", "ชอบ", "เอา",
    "ใช้", "ใช้งาน", "ใส่", "ลบ", "เพิ่ม", "เริ่ม", "เสร็จ", "จบ", "ยัง", "เพิ่ง", "แค่",
    "เพียง", "ทุก", "บาง", "หลาย", "อื่น", "อีก", "ใหม่", "เก่า", "ใหญ่", "เล็ก", "สูง",
    "ต่ำ", "เร็ว", "ช้า", "ยาก", "ง่าย", "สนุก", "เหนื่อย", "ง่วง", "หิว", "ร้อน", "หนาว",
    "ฝน", "ตก", "เช้า", "สาย", "บ่าย", "เย็น", "คืน", "การ", "ความ", "เรื่อง", "ปัญหา",
    "โปรแกรม", "คอม", "คอมพิวเตอร์", "ระบบ", "เครื่อง", "หน้าจอ", "จอ", "อัตโนมัติ",
    "บันทึก", "ตั้งค่า", "โหมด", "คำ", "ประโยค", "กด", "เปลี่ยน", "กลับ", "ต้องการ",
    "ทำงาน", "ประชุม", "รายงาน", "ส่งงาน", "ตาราง", "ข้อมูล", "ชื่อ", "ที่อยู่",
    "เบอร์", "โทร", "แชท", "ตอบ", "ถาม", "บอก", "ฟัง", "พูด", "คุย", "เล่น", "เดิน",
    "ขับ", "รถ", "ทาง", "ซ้าย", "ขวา", "บน", "ล่าง", "ตรง", "ใกล้", "ไกล", "เปิดดู",
    "เข้า", "ออก", "ขึ้น", "ลง", "ทั้ง", "หมด", "ทั้งหมด", "หมายถึง", "เข้าใจ", "สงสัย",
    "อาย", "เสียเวลา", "สะดวก", "ว่าง", "ยุ่ง", "รีบ", "ช้าๆ", "ดีๆ", "มากๆ", "สู้ๆ",
    "ยินดี", "สำเร็จ", "เรียบร้อย", "พร้อม", "หยุด", "พักผ่อน", "ดูแล", "สุขภาพ", "หาย",
    "เจ็บ", "ป่วย", "รวย", "เฮง", "ปัง", "เจ๋ง", "เยี่ยม", "เลิศ", "เบื่อ", "เศร้า",
    "เครียด", "กลัว", "โกรธ", "ขอ", "หา", "เจอ", "พบ", "เกิด", "ตาย", "อยู่ไหน", "ไปไหน",
    "ทำอะไร", "กินข้าว", "กลับบ้าน", "นอนหลับ", "ฝันดี", "ขอให้", "อย่า", "ห้าม", "อาจ",
    "น่าจะ", "คง", "เคย", "เพิ่งจะ", "แถม", "ส่วน", "เฉพาะ", "หลัก", "ไทย", "อังกฤษ",
    "ไหม", "มั้ย", "ป่าว", "เปล่า", "เหรอ", "หรอ", "แหละ", "ล่ะ", "ซิ", "สิ",
    "เออ", "อ้อ", "อืม", "ห๊ะ", "เฮ้ย", "โอ๊ย", "โห", "ว้าว", "กรี๊ด", "บ๊ายบาย", "ฝาก",
    "จอง", "สั่ง", "ส่งของ", "พัสดุ", "เช็ก", "แจ้ง", "เตือน", "สำคัญ", "ด่วน", "ปกติ",
    "พิเศษ", "ฟรี", "ลด", "ร้าน", "ห้าง", "ตลาด", "โรงเรียน", "บริษัท",
    "ออฟฟิศ", "ลูกค้า", "หัวหน้า", "เจ้านาย", "อาจารย์", "หมอ", "เด็ก", "ผู้ใหญ่",
    "เว็บ", "แอป", "ลิงก์", "รหัส", "อีเมล", "รูป", "ภาพ", "คลิป", "เพลง", "หนัง", "เกม",
    "เปิดเครื่อง", "ปิดเครื่อง", "ชาร์จ", "แบต", "เน็ต", "ไวไฟ", "มือถือ", "โน้ตบุ๊ก",
    "เมาส์", "คีย์บอร์ด", "แป้นพิมพ์", "ตัวอักษร", "สวัสดีครับ", "สวัสดีค่ะ", "ขอบคุณครับ",
    "ขอบคุณค่ะ", "ขอโทษครับ", "ขอโทษค่ะ", "ได้เลยครับ", "ได้เลยค่ะ", "ไม่เป็นไร",
    "เป็นไงบ้าง", "สบายดี", "สบายดีไหม", "ทำงานอยู่", "กำลังไป", "ถึงแล้ว", "กลับแล้ว",
    "วันจันทร์", "วันอังคาร", "วันพุธ", "วันพฤหัส", "วันศุกร์", "วันเสาร์", "วันอาทิตย์",
    "คนดี", "คนไทย", "ตอนเช้า", "ตอนเที่ยง", "ตอนเย็น", "ตอนกลางคืน", "เที่ยง", "กลางคืน",
    "ช่วงนี้", "ครั้ง", "แบบ", "แบบนี้", "อย่าง", "อย่างนี้", "เท่า", "พอ", "พอดี",
    "เกิน", "ขาด", "เหลือ", "เต็ม", "ติด", "หลุด", "พัง", "เสีย", "ลื่น", "ลื่นไหล",
    "ชิล", "เท่", "แสบ", "งง", "งอน", "เขิน", "ขำ", "ฮา", "อิอิ", "อุ๊ย", "แหม",
    "กรุณา", "โปรด", "ยินดีต้อนรับ", "สอบถาม", "เพิ่มเติม", "รายละเอียด", "ติดต่อ",
    "ยืนยัน", "ยกเลิก", "ตกลง", "อนุมัติ", "ปฏิเสธ", "เสร็จสิ้น", "รอดำเนินการ",
    "ดำเนินการ", "อัปเดต", "ดาวน์โหลด", "อัปโหลด", "ติดตั้ง", "ถอนการติดตั้ง",
    "หมายเหตุ", "หัวข้อ", "สรุป", "ตัวอย่าง", "คำตอบ", "คำถาม", "วิธี", "ขั้นตอน",
    "ผลลัพธ์", "คะแนน", "อันดับ", "สมาชิก", "บัญชี", "กระเป๋า", "สลิป", "ใบเสร็จ",
    "เห็น", "แตะ", "ปุ่ม", "ต่อเนื่อง", "แน่ใจ", "แนะ", "แนะนำ", "ระบบนี้", "ผู้ใช้",
    "หีบ", "หีบห่อ", "หีบเพลง", "หีบบัตร",
}

DEFAULT_WHITELIST: Set[str] = {
    "ok", "fb", "ig", "dm", "rt", "gg", "wp", "np", "ty", "thx", "pls", "plz",
    "btw", "fyi", "brb", "idk", "tbh", "imo", "afk", "asap", "api", "sdk", "cli",
    "gui", "cmd", "pwd", "src", "txt", "css", "pdf", "png", "jpg", "jpeg", "gif",
    "svg", "mp3", "mp4", "php", "sql", "xml", "yml", "yaml", "csv", "ssh", "ftp",
    "dns", "vpn", "ssl", "tls", "jwt", "url", "uri", "usb", "cpu", "gpu", "ram",
    "ssd", "hdd", "os", "ui", "ux", "qa", "pr", "mr", "ms", "dr", "hr", "pm", "am",
    "km", "cm", "mm", "kg", "mg", "gb", "mb", "kb", "tb", "hz", "khz", "mhz", "ghz",
    "db", "id", "fn", "cb", "msg", "cfg", "tmp", "dir", "lib", "pkg", "env", "str",
    "int", "obj", "btn", "img", "nav", "div", "www", "com", "org", "net", "edu",
    "gov", "exe", "dll", "bat", "ps1", "py", "js", "ts", "jsx", "tsx", "html",
    "555", "5555", "55555", "กทม", "จขกท", "ปปช", "รพ", "มช", "มข", "มอ", "จุฬา",
    "พศ", "คศ", "นส", "ดร", "นพ", "พญ", "บจก", "หจก", "ตลก", "อสม",
}

DEFAULT_SHIELD_RULES = """# เกราะกันคำอายก่อนขึ้นจอ (Pre-Screen Shield)
# รูปแบบ: คำไทยที่ต้องกัก=ตัวอักษรไทยถัดไปที่อนุญาต (คั่นด้วย ,)
# ระบบจะกักตัวอักษรสุดท้ายไว้ใน RAM เพื่อไม่ให้คำนั้นปรากฏบนจอ/โปรเจกเตอร์แม้แต่วินาทีเดียว
หี=บ
หำ=
"""

DEFAULT_PER_APP_RULES = """# กฎแยกตามโปรแกรม (รูปแบบ: ชื่อไฟล์.exe=โหมด)
# โหมดที่รองรับ: zero_switch | en_default | th_default | manual | ignore
cmd.exe=ignore
powershell.exe=ignore
pwsh.exe=ignore
windowsterminal.exe=ignore
wt.exe=ignore
bash.exe=ignore
mintty.exe=ignore
keepass.exe=ignore
1password.exe=ignore
bitwarden.exe=ignore
enpass.exe=ignore
dashlane.exe=ignore
valorant.exe=ignore
valorant-win64-shipping.exe=ignore
cs2.exe=ignore
dota2.exe=ignore
leagueoflegends.exe=ignore
code.exe=en_default
pycharm64.exe=en_default
"""

DATA_DIR = Path.home() / ".smart_lang_switcher"
CONFIG_PATH = DATA_DIR / "config.json"


def ensure_data_dir() -> None:
    """สร้างโฟลเดอร์เก็บตั้งค่าและไฟล์พจนานุกรมภายนอก (รองรับไฟล์คำศัพท์ 60,000+ คำ)"""
    try:
        DATA_DIR.mkdir(parents=True, exist_ok=True)
        for fname, header in [
            ("user_th.txt", "# เพิ่มคำไทยส่วนตัว บรรทัดละ 1 คำ\n"),
            ("user_en.txt", "# เพิ่มคำอังกฤษส่วนตัว บรรทัดละ 1 คำ\n"),
            (
                "dict_th.txt",
                "# วางคลังคำไทยขนาดใหญ่ได้ที่นี่ (1 คำต่อ 1 บรรทัด)\n"
                "# เช่น words_th.txt จาก PyThaiNLP (Apache-2.0, ~60,000+ คำ)\n",
            ),
            (
                "dict_en.txt",
                "# วางคลังคำอังกฤษขนาดใหญ่ได้ที่นี่ (1 คำต่อ 1 บรรทัด)\n",
            ),
        ]:
            fpath = DATA_DIR / fname
            if not fpath.exists():
                fpath.write_text(header, encoding="utf-8")
    except Exception:
        pass


def load_word_file(path: Path, lowercase: bool = False) -> Set[str]:
    words: Set[str] = set()
    if not path.exists():
        return words
    try:
        with path.open("r", encoding="utf-8-sig", errors="ignore") as f:
            for line in f:
                w = line.strip()
                if not w or w.startswith("#"):
                    continue
                if lowercase:
                    w = w.lower()
                if 2 <= len(w) <= 32:
                    words.add(w)
    except Exception:
        pass
    return words


# ==============================================================================
# ส่วนที่ 3: การตั้งค่าโปรแกรม (AppConfig)
# ==============================================================================

@dataclass
class AppConfig:
    mode: str = "zero_switch"            # 'zero_switch' | 'en_default' | 'th_default' | 'manual'
    sensitive_shield: bool = True        # เกราะกันคำอายก่อนขึ้นจอ (กัก ี/ำ ไว้ใน RAM ไม่ให้โผล่!)
    shield_action_on_end: str = "convert_en"  # 'convert_en' | 'flush_th' (เมื่อกด Space/Enter/หยุดพิมพ์)
    shield_idle_ms: int = 1200           # เวลากักไว้สูงสุดเมื่อหยุดพิมพ์กลางคัน
    shield_rules_text: str = DEFAULT_SHIELD_RULES.strip()
    midword_autofix: bool = True         # แก้ไขทันทีเมื่อแน่ใจกลางคำ (ลื่นไหลไม่สะดุด)
    retro_fix_prev: bool = True          # ย้อนแก้คำก่อนหน้า (เช่น คำ 2 ตัวอักษรที่สั้นเกิน) เมื่อคำถัดไปชัดเจน
    per_window_memory: bool = True       # จำภาษาแยกตามหน้าต่าง (แนวคิด KeyboardSwitcher)
    pause_on_fullscreen: bool = True     # พักอัตโนมัติขณะเปิดเกมเต็มจอ (แนวคิด pimpid)
    barcode_guard: bool = True           # กันเครื่องสแกนบาร์โค้ด/มาโครพิมพ์เร็ว (<22ms)
    code_guard: bool = True              # ข้ามตัวแปรโค้ด snake_case / camelCase / URL / Path
    osd_mode: str = "caret"              # 'caret' | 'bottom_right' | 'off'
    enable_shift_backspace: bool = True  # Undo หรือบังคับแก้คำก่อนหน้า (สูงสุด 8 คำ แบบ RightType)
    enable_shift_capslock: bool = True   # แก้ข้อความที่ลากคลุมดำไว้ (แบบ RightLang/RightType/pimpid)
    min_chars: int = 3
    word_idle_ms: int = 550
    return_on_enter: bool = True         # ใช้เฉพาะโหมด en_default / th_default
    return_on_space: bool = False
    return_on_idle: bool = True
    return_idle_sec: float = 3.0
    return_only_if_auto: bool = True
    switch_method: str = "auto"          # 'auto' | 'grave' | 'alt_shift' | 'win_space'
    fallback_shortcut: str = "grave"     # 'none' | 'grave' | 'alt_shift' | 'win_space'
    hotkey: str = "F9"
    sound_feedback: bool = False
    whitelist_text: str = ", ".join(sorted(DEFAULT_WHITELIST)[:40])
    per_app_rules_text: str = DEFAULT_PER_APP_RULES.strip()

    def load(self) -> None:
        ensure_data_dir()
        if not CONFIG_PATH.exists():
            return
        try:
            raw = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
            for key, value in raw.items():
                if hasattr(self, key):
                    setattr(self, key, value)
            if self.mode == "auto_both":
                self.mode = "zero_switch"
        except Exception:
            pass

    def save(self) -> None:
        ensure_data_dir()
        try:
            CONFIG_PATH.write_text(
                json.dumps(asdict(self), ensure_ascii=False, indent=2),
                encoding="utf-8",
            )
        except Exception:
            pass

    def get_whitelist(self) -> Set[str]:
        extra = {
            item.strip().lower()
            for item in re.split(r"[,\n;]+", self.whitelist_text)
            if item.strip()
        }
        return DEFAULT_WHITELIST | extra

    def parse_per_app_rules(self) -> Dict[str, str]:
        rules: Dict[str, str] = {}
        valid_modes = {"zero_switch", "en_default", "th_default", "manual", "ignore"}
        for line in self.per_app_rules_text.splitlines():
            line = line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            app, mode = line.split("=", 1)
            app = app.strip().lower()
            mode = mode.strip().lower()
            if app and mode in valid_modes:
                rules[app] = mode
        return rules

    def parse_shield_rules(self) -> Dict[str, Set[str]]:
        rules: Dict[str, Set[str]] = {}
        for line in self.shield_rules_text.splitlines():
            line = line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            word, allowed_str = line.split("=", 1)
            word = word.strip()
            if len(word) < 2:
                continue
            allowed = {ch.strip() for ch in allowed_str.split(",") if ch.strip()}
            rules[word] = allowed
        return rules


# ==============================================================================
# ส่วนที่ 4: เอนจินตรวจจับภาษาแบบลื่นไหล (LanguageDetector v2.1)
# ==============================================================================

@dataclass
class DetectionResult:
    should_switch: bool
    target_lang: str          # 'en' | 'th' | ''
    en_text: str
    th_text: str
    en_score: float
    th_score: float
    confidence: str = ""      # 'instant' | 'boundary' | 'shield' | ''
    reasons: List[str] = field(default_factory=list)


class LanguageDetector:
    """
    วิเคราะห์ 2 ชั้น + Context Momentum + TH/EN Prefix Index + Smart Guards + Pre-Screen Shield
    เพื่อให้ตัดสินใจได้แม่นยำทั้งแบบกลางคำ (is_boundary=False) และตอนจบคำ (is_boundary=True)
    """

    def __init__(self, config: AppConfig) -> None:
        self.config = config
        self._whitelist: Set[str] = set()
        self._shield_map: Dict[str, Set[str]] = {}
        self._en_words: Set[str] = set()
        self._en_prefixes: Set[str] = set()
        self._th_words: Set[str] = set()
        self._th_prefixes: Set[str] = set()
        self._th_max_len: int = 12
        self.ext_th_count: int = 0
        self.ext_en_count: int = 0
        self.reload_dictionaries()

    def reload_dictionaries(self) -> None:
        ensure_data_dir()
        self._whitelist = self.config.get_whitelist()
        self._shield_map = self.config.parse_shield_rules()

        ext_th = load_word_file(DATA_DIR / "dict_th.txt", lowercase=False)
        usr_th = load_word_file(DATA_DIR / "user_th.txt", lowercase=False)
        ext_en = load_word_file(DATA_DIR / "dict_en.txt", lowercase=True)
        usr_en = load_word_file(DATA_DIR / "user_en.txt", lowercase=True)

        self.ext_th_count = len(ext_th | usr_th)
        self.ext_en_count = len(ext_en | usr_en)

        self._th_words = DEFAULT_TH_WORDS | ext_th | usr_th
        self._en_words = DEFAULT_EN_WORDS | ext_en | usr_en
        self._th_max_len = min(20, max((len(w) for w in self._th_words), default=12))

        th_pref: Set[str] = set()
        for w in self._th_words:
            lim = min(5, len(w) - 1)
            for k in range(2, lim + 1):
                th_pref.add(w[:k])
        self._th_prefixes = th_pref

        en_pref: Set[str] = set()
        for w in self._en_words:
            lim = min(5, len(w) - 1)
            for k in range(3, lim + 1):
                en_pref.add(w[:k])
        self._en_prefixes = en_pref

    def dict_stats(self) -> Tuple[int, int, int, int]:
        return len(self._th_words), self.ext_th_count, len(self._en_words), self.ext_en_count

    def get_shield_allowed(self, th_text: str) -> Optional[Set[str]]:
        if not self.config.sensitive_shield:
            return None
        return self._shield_map.get(th_text)

    def _thai_subword_coverage(self, text: str) -> float:
        n = len(text)
        if n == 0:
            return 0.0
        matched = 0
        i = 0
        while i < n:
            found = 0
            limit = min(self._th_max_len, n - i)
            for length in range(limit, 1, -1):
                if text[i : i + length] in self._th_words:
                    found = length
                    break
            if found > 0:
                matched += found
                i += found
            else:
                i += 1
        return matched / n

    def _is_valid_camelcase_code(self, text: str) -> bool:
        if len(text) < 5 or not text.isascii() or not text.isalpha():
            return False
        if not any(c.islower() for c in text) or not any(c.isupper() for c in text):
            return False
        parts = re.findall(r"[A-Z]?[a-z]+|[A-Z]+(?=[A-Z]|$)", text)
        if len(parts) < 2:
            return False
        for p in parts:
            pl = p.lower()
            if len(pl) == 1:
                if pl not in ("a", "i", "x", "y", "z"):
                    return False
                continue
            if pl in self._en_words:
                continue
            if not any(c in "aeiouy" for c in pl):
                return False
            if len(pl) >= 2 and pl[:2] in EN_BAD_INITIALS:
                return False
            if any(pl[i : i + 2] in EN_BAD_BIGRAMS for i in range(len(pl) - 1)):
                return False
        return True

    def _is_code_or_special(self, en_text: str) -> Optional[str]:
        if not self.config.code_guard:
            return None
        low = en_text.lower()
        if any(tok in low for tok in ("http:", "https:", "www.", "://", "@")):
            return "URL หรืออีเมล"
        if en_text.startswith(("./", "../", "--", "0x", "0X")) or re.match(r"^[a-zA-Z]:\\", en_text):
            return "Path / Flag / Hex"
        if re.fullmatch(r"[A-Za-z][A-Za-z0-9]*(_[A-Za-z0-9]+)+", en_text):
            return "ตัวแปร snake_case"
        if en_text.startswith(("#", "$")) and re.fullmatch(r"[#$][A-Za-z0-9_]+", en_text):
            return "Tag / ตัวแปรโค้ด"
        if self._is_valid_camelcase_code(en_text):
            return "ตัวแปร camelCase"
        return None

    def score_thai(self, text: str, is_partial: bool = False) -> Tuple[float, bool, List[str]]:
        reasons: List[str] = []
        score = 0.0
        hard_illegal = False
        n = len(text)
        if n == 0:
            return -10.0, True, ["ข้อความไทยว่าง"]

        if text in self._th_words:
            score += 9.5
            reasons.append(f"TH: ตรงคลังคำไทย '{text}' (+9.5)")
        elif is_partial and n >= 2 and text in self._th_prefixes:
            score += 2.5
            reasons.append("TH: ตรงคำขึ้นต้น (Prefix) ของคำไทย (+2.5)")
        elif n >= 4:
            cov = self._thai_subword_coverage(text)
            if cov >= 0.75:
                score += 7.5
                reasons.append(f"TH: ตัดคำย่อยไทยตรง {cov:.0%} (+7.5)")
            elif cov >= 0.55:
                score += 3.5
                reasons.append(f"TH: พบคำย่อยไทย {cov:.0%} (+3.5)")

        first = text[0]
        if first in TH_COMBINING or first in {"ะ", "า", "ำ", "ๆ", "ฯ", "ๅ"}:
            score -= 10.5
            hard_illegal = True
            reasons.append(f"TH: ขึ้นต้นด้วย '{first}' ผิดหลักภาษาไทย (-10.5)")

        vowel_count = 0
        consonant_count = 0
        for idx, ch in enumerate(text):
            prev = text[idx - 1] if idx > 0 else ""

            if ch in TH_CONSONANTS:
                consonant_count += 1
            if ch in TH_LEADING_VOWELS or ch in TH_UPPER_LOWER_VOWELS or ch in {"ะ", "า", "ำ"}:
                vowel_count += 1

            if ch in set('().,;"\'+-*/_=%@#&!<>?[]{}|\\`~'):
                if idx < n - 1:
                    score -= 6.5
                    hard_illegal = True
                    reasons.append(f"TH: มีเครื่องหมาย '{ch}' กลางคำ (-6.5)")
                else:
                    score -= 1.5
            elif ch in TH_DIGITS and any(c in TH_CONSONANTS for c in text):
                score -= 5.0
                hard_illegal = True
                reasons.append(f"TH: เลขไทย '{ch}' ปนกับพยัญชนะ (-5.0)")
            elif ch in EN_LETTERS:
                score -= 5.0
                hard_illegal = True
                reasons.append(f"TH: อักษรอังกฤษ '{ch}' ปนในคำไทย (-5.0)")
            elif ch in TH_RARE_CHARS:
                score -= 2.2
                reasons.append(f"TH: อักขระหายาก '{ch}' (-2.2)")

            if prev in TH_LEADING_VOWELS and ch in TH_SPECIAL_FOLLOW_BAD:
                score -= 10.0
                hard_illegal = True
                reasons.append(f"TH: ลำดับสระนำผิด '{prev}{ch}' (-10.0)")
            if prev in TH_TONE_MARKS and ch in TH_TONE_MARKS:
                score -= 9.5
                hard_illegal = True
                reasons.append(f"TH: วรรณยุกต์ซ้อน '{prev}{ch}' (-9.5)")
            if prev in TH_TONE_MARKS and ch in TH_UPPER_LOWER_VOWELS:
                score -= 9.5
                hard_illegal = True
                reasons.append(f"TH: วรรณยุกต์อยู่หน้าสระบน/ล่าง '{prev}{ch}' (-9.5)")
            if prev in TH_UPPER_LOWER_VOWELS and ch in TH_UPPER_LOWER_VOWELS:
                score -= 9.0
                hard_illegal = True
                reasons.append(f"TH: สระบน/ล่างซ้อน '{prev}{ch}' (-9.0)")
            if prev in {"ะ", "า", "ำ"} and (ch in TH_COMBINING or ch in {"ะ", "า", "ำ"}):
                score -= 9.0
                hard_illegal = True
                reasons.append(f"TH: ลำดับผิด '{prev}{ch}' (-9.0)")
            if prev in TH_UPPER_LOWER_VOWELS and ch in {"ะ", "ำ", "า"}:
                score -= 8.5
                hard_illegal = True
                reasons.append(f"TH: '{prev}{ch}' ผิดหลักการสะกด (-8.5)")

        if not is_partial and n >= 2:
            last = text[-1]
            if last in TH_LEADING_VOWELS:
                score -= 6.5
                hard_illegal = True
                reasons.append(f"TH: จบคำด้วยสระนำ '{last}' (-6.5)")
            elif last == "ั":
                score -= 7.0
                hard_illegal = True
                reasons.append("TH: จบคำด้วย 'ั' (-7.0)")
            elif last == "ื":
                score -= 5.0
                hard_illegal = True
                reasons.append("TH: จบคำด้วย 'ื' ลอย (-5.0)")
            elif last == "็":
                score -= 5.5
                hard_illegal = True
                reasons.append("TH: จบคำด้วย '็' (-5.5)")

        if n >= 4 and vowel_count == 0 and text not in self._th_words:
            score -= 3.5
            reasons.append("TH: ไม่มีสระเลย (-3.5)")
        elif consonant_count >= 1 and vowel_count >= 1 and not hard_illegal:
            score += 2.0
            reasons.append("TH: โครงสร้างพยัญชนะ+สระถูกต้อง (+2.0)")

        return score, hard_illegal, reasons

    def score_english(self, text: str, is_partial: bool = False) -> Tuple[float, bool, bool, List[str]]:
        """คืนค่า (score, has_mid_anomaly, is_exact_word, reasons)"""
        reasons: List[str] = []
        score = 0.0
        has_mid_anomaly = False
        is_exact_word = False
        n = len(text)
        if n == 0:
            return -10.0, False, False, ["ข้อความอังกฤษว่าง"]

        stripped_end = text.rstrip(".,;:!?)]")
        low = text.lower()
        stripped_low = stripped_end.lower()

        if (stripped_low in self._en_words and len(stripped_low) >= 2) or (low in self._en_words):
            score += 9.5
            is_exact_word = True
            reasons.append(f"EN: ตรงคลังคำอังกฤษ '{stripped_low or low}' (+9.5)")
        elif is_partial and len(low) >= 3 and low in self._en_prefixes:
            score += 3.0
            reasons.append(f"EN: ตรงคำขึ้นต้น (Prefix) ของคำอังกฤษ (+3.0)")

        has_alpha = any(ch in EN_LETTERS for ch in text)
        for idx, ch in enumerate(text):
            if ch not in EN_LETTERS and has_alpha:
                if idx < n - 1:
                    if ch == "'" and idx >= 1 and text[idx + 1 :].lower() in {"t", "s", "m", "re", "ve", "ll", "d"}:
                        continue
                    score -= 6.5
                    has_mid_anomaly = True
                    reasons.append(f"EN: เครื่องหมาย/ตัวเลข '{ch}' กลางคำ (-6.5)")
                elif ch in "[]^`|\\":
                    score -= 4.5
                    has_mid_anomaly = True
                    reasons.append(f"EN: ลงท้ายสัญลักษณ์แปลก '{ch}' (-4.5)")
                elif ch in ";,":
                    score -= 0.5
                elif ch in "0123456789":
                    score -= 1.0

        alpha_chars = [c.lower() for c in stripped_end if c in EN_LETTERS]
        if len(alpha_chars) == 1 and n >= 2 and alpha_chars[0] not in ("a", "i"):
            if text[-1] in ",.;'[]":
                score -= 4.0
                reasons.append(f"EN: '{text}' ไม่ใช่คำอังกฤษสั้นที่ถูกต้อง (-4.0)")

        if has_alpha and n >= 3:
            is_all_upper = all((not c.isalpha()) or c.isupper() for c in text)
            if not is_all_upper:
                mid_caps = sum(1 for c in text[1:] if c.isupper())
                if mid_caps >= 1 and not is_exact_word and not self._is_valid_camelcase_code(text):
                    score -= 4.5 * mid_caps
                    has_mid_anomaly = True
                    reasons.append(f"EN: ตัวพิมพ์ใหญ่กลางคำ {mid_caps} ตัว (-{4.5 * mid_caps:.1f})")

        if len(alpha_chars) >= 3:
            v_count = sum(1 for c in alpha_chars if c in "aeiouy")
            if v_count == 0:
                score -= 4.5
                reasons.append("EN: ไม่มีสระ a/e/i/o/u/y (-4.5)")
            else:
                ratio = v_count / len(alpha_chars)
                if 0.2 <= ratio <= 0.65:
                    score += 1.5
                    reasons.append(f"EN: สัดส่วนสระสมเหตุสมผล {ratio:.0%} (+1.5)")

        if len(alpha_chars) >= 2:
            initial = alpha_chars[0] + alpha_chars[1]
            if initial in EN_BAD_INITIALS and not is_exact_word:
                score -= 3.8
                reasons.append(f"EN: คู่ขึ้นต้น '{initial}' ผิดธรรมชาติ (-3.8)")

            common_hits = 0
            bad_hits = 0
            for i in range(len(alpha_chars) - 1):
                bg = alpha_chars[i] + alpha_chars[i + 1]
                if bg in EN_COMMON_BIGRAMS:
                    common_hits += 1
                elif bg in EN_BAD_BIGRAMS:
                    bad_hits += 1
            if common_hits > 0:
                bonus = min(3.5, common_hits * 0.75)
                score += bonus
                reasons.append(f"EN: bigram พบบ่อย {common_hits} คู่ (+{bonus:.1f})")
            if bad_hits > 0:
                penalty = min(6.0, bad_hits * 1.8)
                score -= penalty
                reasons.append(f"EN: bigram แปลก {bad_hits} คู่ (-{penalty:.1f})")

        if len(stripped_low) >= 4 and stripped_low.endswith(
            ("ing", "tion", "ment", "ness", "able", "ly", "ed", "er", "es")
        ):
            score += 2.0
            reasons.append("EN: suffix ภาษาอังกฤษ (+2.0)")

        return score, has_mid_anomaly, is_exact_word, reasons

    def _should_ignore(self, en_text: str, th_text: str) -> Optional[str]:
        if len(en_text) < 2:
            return "สั้นเกินไป (< 2 ตัว)"
        if any(ch.isspace() for ch in en_text):
            return "มีช่องว่าง"
        if re.fullmatch(r"[0-9.,:+\-*/%=]+", en_text):
            return "ตัวเลขหรือสมการ"
        stripped_en = en_text.rstrip(".,;:!?)]").lower()
        if en_text.lower() in self._whitelist or stripped_en in self._whitelist:
            return f"อยู่ใน Whitelist ('{stripped_en}')"
        if th_text in self._whitelist:
            return f"อยู่ใน Whitelist ('{th_text}')"
        code_reason = self._is_code_or_special(en_text)
        if code_reason:
            return f"Code Guard ({code_reason})"
        return None

    def evaluate(
        self,
        en_text: str,
        th_text: str,
        current_lang: str,
        is_boundary: bool = True,
        prev_lang_hint: str = "",
        force_min_chars: Optional[int] = None,
    ) -> DetectionResult:
        ignore_reason = self._should_ignore(en_text, th_text)
        if ignore_reason:
            return DetectionResult(False, "", en_text, th_text, 0.0, 0.0, "", [f"ข้าม: {ignore_reason}"])

        # เกราะกันคำอายในระดับ evaluation (กรณีไม่ได้ดักผ่าน buffer เช่น Benchmark / ข้อความเต็ม)
        if (
            self.config.sensitive_shield
            and current_lang == "th"
            and th_text not in self._th_words
        ):
            for s_word, allowed in self._shield_map.items():
                if th_text.startswith(s_word) and len(th_text) > len(s_word):
                    next_ch = th_text[len(s_word)]
                    if next_ch not in allowed:
                        return DetectionResult(
                            True, "en", en_text, th_text, 9.0, -5.0, "shield",
                            ["Shield: ตรวจพบต้นคำเสี่ยงที่ต่อด้วยอักษรไม่ใช่คำไทยปกติ → สลับ EN"],
                        )

        min_len = force_min_chars if force_min_chars is not None else max(2, int(self.config.min_chars))
        if len(en_text) < min_len:
            return DetectionResult(
                False, "", en_text, th_text, 0.0, 0.0, "",
                [f"รออีกนิด: ความยาว {len(en_text)} < {min_len}"],
            )

        en_score, en_mid_anomaly, en_exact, en_reasons = self.score_english(en_text, is_partial=not is_boundary)
        th_score, th_hard_illegal, th_reasons = self.score_thai(th_text, is_partial=not is_boundary)
        reasons = en_reasons + th_reasons

        if prev_lang_hint == "th" and not th_hard_illegal:
            th_score += 1.2
            reasons.append("บริบท: คำก่อนหน้าเป็นไทย (+1.2)")
        elif prev_lang_hint == "en" and en_score > 0:
            en_score += 1.2
            reasons.append("บริบท: คำก่อนหน้าเป็นอังกฤษ (+1.2)")

        if en_text.lower() in TH_EN_COLLISIONS and th_text in self._th_words and en_exact:
            reasons.append(f"ป้องกันคำทับซ้อน: '{en_text}' / '{th_text}' รอดูบริบทต่อ")
            return DetectionResult(False, "", en_text, th_text, en_score, th_score, "", reasons)

        if current_lang == "en" and en_text.endswith(",") and th_text in self._th_words and not en_exact:
            th_score += 2.0
            reasons.append(f"TH: ลงท้าย ',' ที่แปลงเป็น 'ม' ตรงคำ '{th_text}' (+2.0)")

        if current_lang == "en":
            if th_hard_illegal and th_score < 2.0:
                reasons.append("ตัดสิน: ฝั่งไทยก็ผิดหลักภาษา จึงคง EN")
                return DetectionResult(False, "", en_text, th_text, en_score, th_score, "", reasons)

            diff = th_score - en_score
            if is_boundary:
                if th_score >= 1.5 and diff >= 4.0 and en_score <= 3.5:
                    reasons.append(f"ตัดสิน (จบคำ): สลับ EN → TH (ต่าง {diff:.1f})")
                    return DetectionResult(True, "th", en_text, th_text, en_score, th_score, "boundary", reasons)
            else:
                if (en_mid_anomaly and th_score >= 1.5 and diff >= 6.0) or (
                    th_score >= 3.0 and en_score <= -3.5 and diff >= 7.5
                ) or (th_text in self._th_words and len(th_text) >= 4 and diff >= 7.0):
                    reasons.append(f"ตัดสิน (กลางคำลื่นไหล): สลับ EN → TH ทันที (ต่าง {diff:.1f})")
                    return DetectionResult(True, "th", en_text, th_text, en_score, th_score, "instant", reasons)

        elif current_lang == "th":
            diff = en_score - th_score
            if is_boundary:
                if en_score >= 1.5 and diff >= 4.0 and th_score <= 3.5:
                    reasons.append(f"ตัดสิน (จบคำ): สลับ TH → EN (ต่าง {diff:.1f})")
                    return DetectionResult(True, "en", en_text, th_text, en_score, th_score, "boundary", reasons)
            else:
                if (th_hard_illegal and en_score >= 2.0 and diff >= 6.5) or (
                    en_exact and len(en_text) >= 4 and diff >= 7.0
                ):
                    reasons.append(f"ตัดสิน (กลางคำลื่นไหล): สลับ TH → EN ทันที (ต่าง {diff:.1f})")
                    return DetectionResult(True, "en", en_text, th_text, en_score, th_score, "instant", reasons)

        reasons.append("ตัดสิน: คงภาษาเดิม (ยังไม่ชัวร์พอที่จะสลับ)")
        return DetectionResult(False, "", en_text, th_text, en_score, th_score, "", reasons)

    def evaluate_strokes(
        self,
        strokes: List[KeyStroke],
        current_lang: str,
        is_boundary: bool = True,
        prev_lang_hint: str = "",
        force_min_chars: Optional[int] = None,
    ) -> DetectionResult:
        return self.evaluate(
            convert_strokes(strokes, "en"),
            convert_strokes(strokes, "th"),
            current_lang,
            is_boundary=is_boundary,
            prev_lang_hint=prev_lang_hint,
            force_min_chars=force_min_chars,
        )

    def simulate_zero_switch(
        self, raw_typed: str, start_lang: str
    ) -> Tuple[str, str, List[str], bool]:
        """
        จำลองการพิมพ์จริงทีละตัวอักษรรวม Pre-Screen Shield
        คืนค่า: (ผลลัพธ์สุดท้าย, ภาษาสุดท้าย, ไทม์ไลน์เหตุการณ์, มีคำต้องห้ามหลุดขึ้นจอหรือไม่)
        """
        curr_lang = start_lang
        buf_en = ""
        buf_th = ""
        output = ""
        events: List[str] = []
        prev_lang_hint = ""
        word_history: List[Tuple[str, str, str, str]] = []
        shield_held = 0
        leaked_sensitive = False
        shield_keys = set(self._shield_map.keys()) if self.config.sensitive_shield else set()

        def _check_leak(screen_now: str) -> None:
            nonlocal leaked_sensitive
            for sw in shield_keys:
                if sw in screen_now and not any(sw + a in screen_now for a in self._shield_map.get(sw, set())):
                    # ถ้ายังพิมพ์ไม่จบหรือหลุดแสดง bare word
                    leaked_sensitive = True

        for idx, raw_ch in enumerate(raw_typed):
            if raw_ch == " ":
                if shield_held > 0:
                    if self.config.shield_action_on_end == "convert_en":
                        vis_len = len(buf_en) - shield_held
                        if vis_len > 0:
                            output = output[:-vis_len]
                        output += buf_en + " "
                        events.append(
                            f"[ตัวที่ {idx+1} / Shield + Space] แปลงคำเสี่ยง → '{buf_en}' [EN] (ไม่เคยแสดงบนจอ!)"
                        )
                        curr_lang = "en"
                        prev_lang_hint = "en"
                        word_history.append((buf_en, buf_th, "en", " "))
                    else:
                        output += buf_th[-shield_held:] + " "
                        word_history.append((buf_en, buf_th, "th", " "))
                    shield_held = 0
                    buf_en = ""
                    buf_th = ""
                    continue

                if buf_en:
                    res = self.evaluate(buf_en, buf_th, curr_lang, is_boundary=True, prev_lang_hint=prev_lang_hint)
                    if res.should_switch:
                        old_txt = buf_en if curr_lang == "en" else buf_th
                        new_txt = buf_th if res.target_lang == "th" else buf_en
                        if len(old_txt) > 0 and output.endswith(old_txt):
                            output = output[:-len(old_txt)] + new_txt + " "
                        else:
                            output += " "
                        if res.confidence == "shield":
                            events.append(f"[ตัวที่ {idx+1} / Shield] แปลงคำเสี่ยง → '{new_txt}' [EN]")
                        else:
                            events.append(
                                f"[ตัวที่ {idx+1} / Space] แก้จบคำ {curr_lang.upper()}→{res.target_lang.upper()}: '{old_txt}' → '{new_txt}'"
                            )
                        curr_lang = res.target_lang
                        prev_lang_hint = curr_lang
                        word_history.append((buf_en, buf_th, curr_lang, " "))
                    else:
                        output += " "
                        word_history.append((buf_en, buf_th, curr_lang, " "))
                        _, _, ee, _ = self.score_english(buf_en)
                        ts, ti, _ = self.score_thai(buf_th)
                        if curr_lang == "en" and ee:
                            prev_lang_hint = "en"
                        elif curr_lang == "th" and (ts >= 5.0 and not ti):
                            prev_lang_hint = "th"
                    buf_en = ""
                    buf_th = ""
                else:
                    output += " "
                continue

            en_c, th_c = convert_text_pair(raw_ch, start_lang)
            buf_en += en_c
            buf_th += th_c

            # 1. กรณีมีตัวอักษรถูก Shield กักไว้ใน RAM อยู่แล้ว -> ตัดสินทันทีที่ตัวที่ 3!
            if shield_held > 0 and curr_lang == "th":
                base_th = buf_th[:-1]
                allowed = self.get_shield_allowed(base_th) or set()
                if th_c in allowed:
                    release_txt = buf_th[-(shield_held + 1) :]
                    output += release_txt
                    shield_held = 0
                    events.append(
                        f"[ตัวที่ {idx+1} / Shield ปล่อยผ่าน] ต่อคำไทยถูกต้อง '{buf_th}' → แสดงบนจอทันที!"
                    )
                    continue
                else:
                    vis_len = (len(buf_en) - 1) - shield_held
                    vis_preview = output[-vis_len:] if vis_len > 0 else ""
                    if vis_len > 0:
                        output = output[:-vis_len]
                    output += buf_en
                    events.append(
                        f"[ตัวที่ {idx+1} / Shield → EN] ลบ '{vis_preview}' → พิมพ์ '{buf_en}' (คำเสี่ยงไม่เคยขึ้นจอ!)"
                    )
                    shield_held = 0
                    curr_lang = "en"
                    prev_lang_hint = "en"
                    buf_en = ""
                    buf_th = ""
                    continue

            # 2. ตรวจว่าตัวอักษรนี้ทำให้ครบคำต้องห้ามใน Pre-Screen Shield หรือไม่
            if (
                self.config.sensitive_shield
                and curr_lang == "th"
                and self.get_shield_allowed(buf_th) is not None
            ):
                shield_held = 1
                events.append(
                    f"[ตัวที่ {idx+1} / Shield กักไว้ใน RAM] กักตัวที่ {idx+1} ไว้! (หน้าจอยังเห็นแค่ '{buf_th[:-1]}')"
                )
                continue

            # แสดงตัวอักษรปกติลงบนจอ
            output += (en_c if curr_lang == "en" else th_c)
            _check_leak(output)

            # 3. ตรวจ Mid-word Zero-Switch ตามปกติ
            if self.config.midword_autofix:
                res = self.evaluate(buf_en, buf_th, curr_lang, is_boundary=False, prev_lang_hint=prev_lang_hint)
                if res.should_switch:
                    old_txt = buf_en if curr_lang == "en" else buf_th
                    new_txt = buf_th if res.target_lang == "th" else buf_en
                    if old_txt and output.endswith(old_txt):
                        output = output[:-len(old_txt)] + new_txt

                    if self.config.retro_fix_prev and word_history:
                        pe, pt, pl, psep = word_history[-1]
                        if pl == curr_lang and len(pe) <= 3 and psep == " ":
                            prev_res = self.evaluate(pe, pt, curr_lang, is_boundary=True, force_min_chars=2)
                            if prev_res.should_switch and prev_res.target_lang == res.target_lang:
                                prev_old = pe if curr_lang == "en" else pt
                                prev_new = pt if res.target_lang == "th" else pe
                                old_tail = prev_old + " " + new_txt
                                if output.endswith(old_tail):
                                    output = output[:-len(old_tail)] + prev_new + " " + new_txt
                                    word_history[-1] = (pe, pt, res.target_lang, " ")
                                    events.append(
                                        f"[ตัวที่ {idx+1} / Retro-Fix] ย้อนแก้คำสั้น '{prev_old}' → '{prev_new}'!"
                                    )

                    events.append(
                        f"[ตัวที่ {idx+1} / กลางคำ] สลับลื่นไหล {curr_lang.upper()}→{res.target_lang.upper()}: '{old_txt}' → '{new_txt}'"
                    )
                    curr_lang = res.target_lang
                    prev_lang_hint = curr_lang
                    buf_en = ""
                    buf_th = ""

        # จบประโยค / หยุดพิมพ์
        if shield_held > 0:
            if self.config.shield_action_on_end == "convert_en":
                vis_len = len(buf_en) - shield_held
                if vis_len > 0:
                    output = output[:-vis_len]
                output += buf_en
                events.append(f"[หยุดพิมพ์ / Shield → EN] แปลงคำเสี่ยง → '{buf_en}' [EN] (ไม่เคยแสดงบนจอ!)")
                curr_lang = "en"
            else:
                output += buf_th[-shield_held:]
                events.append("[หยุดพิมพ์ / Shield] ปล่อยตัวอักษรไทยที่กักไว้")
        elif buf_en:
            res = self.evaluate(buf_en, buf_th, curr_lang, is_boundary=True, prev_lang_hint=prev_lang_hint)
            if res.should_switch:
                old_txt = buf_en if curr_lang == "en" else buf_th
                new_txt = buf_th if res.target_lang == "th" else buf_en
                if old_txt and output.endswith(old_txt):
                    output = output[:-len(old_txt)] + new_txt
                events.append(
                    f"[หยุดพิมพ์] แก้คำสุดท้าย {curr_lang.upper()}→{res.target_lang.upper()}: '{old_txt}' → '{new_txt}'"
                )
                curr_lang = res.target_lang

        if not events:
            events.append("ไม่มีการสลับภาษา (ข้อความเดิมถูกต้องตามโหมดหรืออยู่ในข้อยกเว้น)")
        return output, curr_lang, events, leaked_sensitive

    def run_benchmark(self) -> Tuple[int, int, List[str]]:
        """ชุดทดสอบความแม่นยำอัตโนมัติ (คำปกติ + โค้ด + Pre-Screen Shield แบบ Zero-Flash)"""
        word_cases = [
            ("l;ylfu", "en", "th"),
            ("-v[86I", "en", "th"),
            ("8iy[", "en", "th"),
            ("c]h;", "en", "th"),
            ("gxHo", "en", "th"),
            ("wfh", "en", "th"),
            ("vp^j", "en", "th"),
            ("me'ko", "en", "th"),
            ("mew,", "en", "th"),
            ("w,j", "en", "th"),
            ("dki", "en", "th"),
            ("้ำสสน", "th", "en"),
            ("ไนพสก", "th", "en"),
            ("ีหำพ", "th", "en"),
            ("พำะีพื", "th", "en"),
            ("ดรสำ", "th", "en"),
            ("นยำื", "th", "en"),
            ("ฟสหน", "th", "en"),
            ("หียำพ", "th", "en"),      # super
            ("หำสำแะ", "th", "en"),     # select
            ("หียยนพะ", "th", "en"),    # support
            ("หำพอำพ", "th", "en"),     # server
            ("หีบ", "th", ""),          # คำไทยจริง (ห้ามสลับ!)
            ("แนะ", "th", ""),
            ("ทำ", "th", ""),
            ("hello", "en", ""),
            ("return;", "en", ""),
            ("hello,", "en", ""),
            ("don't", "en", ""),
            ("github", "en", ""),
            ("สวัสดี", "th", ""),
            ("ขอบคุณ", "th", ""),
            ("กำลังทำงาน", "th", ""),
            ("getUser", "en", ""),
            ("myVariable", "en", ""),
            ("user_id", "en", ""),
            ("https://google.com", "en", ""),
            ("test@mail.com", "en", ""),
            ("--verbose", "en", ""),
            ("api", "en", ""),
            ("5555", "en", ""),
            ("me", "en", ""),
            ("cat", "en", ""),
        ]
        # ชุดทดสอบ Zero-Flash Pre-Screen Shield (เช็คทั้งผลลัพธ์ AND ยืนยันว่าไม่เคยหลุดขึ้นจอ!)
        shield_cases = [
            ("หียำพ", "th", "super", "en"),      # super
            ("หำสำแะ", "th", "select", "en"),    # select
            ("หียยนพะ", "th", "support", "en"),  # support
            ("หำพอำพ", "th", "server", "en"),    # server
            ("หีิทระ", "th", "submit", "en"),    # submit
            ("หีบ", "th", "หีบ", "th"),          # valid Thai!
        ]

        passed = 0
        details: List[str] = []

        for word, lang, expected in word_cases:
            en_t, th_t = convert_text_pair(word, lang)
            res = self.evaluate(en_t, th_t, lang, is_boundary=True)
            actual = res.target_lang if res.should_switch else ""
            if actual == expected:
                passed += 1
            else:
                details.append(
                    f"✗ '{word}' ({lang.upper()}) -> ได้ '{actual or 'ไม่สลับ'}' "
                    f"แต่คาด '{expected or 'ไม่สลับ'}' (EN:{res.en_score:+.1f} / TH:{res.th_score:+.1f})"
                )

        for raw, lang, exp_out, exp_lang in shield_cases:
            out, end_lang, _evs, leaked = self.simulate_zero_switch(raw, lang)
            if out == exp_out and end_lang == exp_lang and not leaked:
                passed += 1
            else:
                leak_note = " [คำเสี่ยงหลุดขึ้นจอ!]" if leaked else ""
                details.append(
                    f"✗ [Shield] คาด '{exp_out}' ({exp_lang.upper()}) แต่ได้ '{out}' ({end_lang.upper()}){leak_note}"
                )

        return passed, len(word_cases) + len(shield_cases), details


# ==============================================================================
# ส่วนที่ 5: ตัวควบคุม Windows Win32 API (Hook, Clipboard, Fullscreen, Caret)
# ==============================================================================

if IS_WINDOWS:
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

    ULONG_PTR = ctypes.c_size_t
    LONG_PTR = ctypes.c_ssize_t

    WH_KEYBOARD_LL = 13
    WH_MOUSE_LL = 14
    WM_KEYDOWN = 0x0100
    WM_KEYUP = 0x0101
    WM_SYSKEYDOWN = 0x0104
    WM_SYSKEYUP = 0x0105
    WM_LBUTTONDOWN = 0x0201
    WM_RBUTTONDOWN = 0x0204
    WM_MBUTTONDOWN = 0x0207
    WM_QUIT = 0x0012
    WM_INPUTLANGCHANGEREQUEST = 0x0050

    INPUT_KEYBOARD = 1
    KEYEVENTF_KEYUP = 0x0002
    KEYEVENTF_UNICODE = 0x0004
    LLKHF_INJECTED = 0x10

    PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
    MAGIC_EXTRA_INFO = 0x51A774A2

    CF_UNICODETEXT = 13
    GMEM_MOVEABLE = 0x0002
    GWL_STYLE = -16
    GWL_EXSTYLE = -20
    WS_CAPTION = 0x00C00000
    WS_EX_TOPMOST = 0x00000008
    WS_EX_TRANSPARENT = 0x00000020
    WS_EX_TOOLWINDOW = 0x00000080
    WS_EX_NOACTIVATE = 0x08000000
    SW_SHOWNOACTIVATE = 4
    SW_HIDE = 0
    MONITOR_DEFAULTTONEAREST = 2

    class KBDLLHOOKSTRUCT(ctypes.Structure):
        _fields_ = [
            ("vkCode", wintypes.DWORD),
            ("scanCode", wintypes.DWORD),
            ("flags", wintypes.DWORD),
            ("time", wintypes.DWORD),
            ("dwExtraInfo", ULONG_PTR),
        ]

    class MOUSEINPUT(ctypes.Structure):
        _fields_ = [
            ("dx", wintypes.LONG),
            ("dy", wintypes.LONG),
            ("mouseData", wintypes.DWORD),
            ("dwFlags", wintypes.DWORD),
            ("time", wintypes.DWORD),
            ("dwExtraInfo", ULONG_PTR),
        ]

    class KEYBDINPUT(ctypes.Structure):
        _fields_ = [
            ("wVk", wintypes.WORD),
            ("wScan", wintypes.WORD),
            ("dwFlags", wintypes.DWORD),
            ("time", wintypes.DWORD),
            ("dwExtraInfo", ULONG_PTR),
        ]

    class HARDWAREINPUT(ctypes.Structure):
        _fields_ = [
            ("uMsg", wintypes.DWORD),
            ("wParamL", wintypes.WORD),
            ("wParamH", wintypes.WORD),
        ]

    class INPUT_UNION(ctypes.Union):
        _fields_ = [
            ("mi", MOUSEINPUT),
            ("ki", KEYBDINPUT),
            ("hi", HARDWAREINPUT),
        ]

    class INPUT(ctypes.Structure):
        _fields_ = [
            ("type", wintypes.DWORD),
            ("union", INPUT_UNION),
        ]

    class GUITHREADINFO(ctypes.Structure):
        _fields_ = [
            ("cbSize", wintypes.DWORD),
            ("flags", wintypes.DWORD),
            ("hwndActive", wintypes.HWND),
            ("hwndFocus", wintypes.HWND),
            ("hwndCapture", wintypes.HWND),
            ("hwndMenuOwner", wintypes.HWND),
            ("hwndMoveSize", wintypes.HWND),
            ("hwndCaret", wintypes.HWND),
            ("rcCaret", wintypes.RECT),
        ]

    class MONITORINFO(ctypes.Structure):
        _fields_ = [
            ("cbSize", wintypes.DWORD),
            ("rcMonitor", wintypes.RECT),
            ("rcWork", wintypes.RECT),
            ("dwFlags", wintypes.DWORD),
        ]

    HOOKPROC = ctypes.WINFUNCTYPE(LONG_PTR, ctypes.c_int, wintypes.WPARAM, wintypes.LPARAM)

    user32.SetWindowsHookExW.argtypes = [ctypes.c_int, HOOKPROC, wintypes.HINSTANCE, wintypes.DWORD]
    user32.SetWindowsHookExW.restype = wintypes.HHOOK
    user32.CallNextHookEx.argtypes = [wintypes.HHOOK, ctypes.c_int, wintypes.WPARAM, wintypes.LPARAM]
    user32.CallNextHookEx.restype = LONG_PTR
    user32.UnhookWindowsHookEx.argtypes = [wintypes.HHOOK]
    user32.UnhookWindowsHookEx.restype = wintypes.BOOL
    user32.GetMessageW.argtypes = [ctypes.POINTER(wintypes.MSG), wintypes.HWND, wintypes.UINT, wintypes.UINT]
    user32.GetMessageW.restype = wintypes.BOOL
    user32.TranslateMessage.argtypes = [ctypes.POINTER(wintypes.MSG)]
    user32.TranslateMessage.restype = wintypes.BOOL
    user32.DispatchMessageW.argtypes = [ctypes.POINTER(wintypes.MSG)]
    user32.DispatchMessageW.restype = LONG_PTR
    user32.PostThreadMessageW.argtypes = [wintypes.DWORD, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user32.PostThreadMessageW.restype = wintypes.BOOL
    user32.GetForegroundWindow.argtypes = []
    user32.GetForegroundWindow.restype = wintypes.HWND
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowThreadProcessId.restype = wintypes.DWORD
    user32.GetGUIThreadInfo.argtypes = [wintypes.DWORD, ctypes.POINTER(GUITHREADINFO)]
    user32.GetGUIThreadInfo.restype = wintypes.BOOL
    user32.GetKeyboardLayout.argtypes = [wintypes.DWORD]
    user32.GetKeyboardLayout.restype = wintypes.HKL
    user32.GetKeyboardLayoutList.argtypes = [ctypes.c_int, ctypes.POINTER(wintypes.HKL)]
    user32.GetKeyboardLayoutList.restype = ctypes.c_int
    user32.LoadKeyboardLayoutW.argtypes = [wintypes.LPCWSTR, wintypes.UINT]
    user32.LoadKeyboardLayoutW.restype = wintypes.HKL
    user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user32.PostMessageW.restype = wintypes.BOOL
    user32.GetKeyState.argtypes = [ctypes.c_int]
    user32.GetKeyState.restype = ctypes.c_short
    user32.GetAsyncKeyState.argtypes = [ctypes.c_int]
    user32.GetAsyncKeyState.restype = ctypes.c_short
    user32.SendInput.argtypes = [wintypes.UINT, ctypes.POINTER(INPUT), ctypes.c_int]
    user32.SendInput.restype = wintypes.UINT
    user32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.GetWindowRect.restype = wintypes.BOOL
    user32.MonitorFromWindow.argtypes = [wintypes.HWND, wintypes.DWORD]
    user32.MonitorFromWindow.restype = wintypes.HMONITOR
    user32.GetMonitorInfoW.argtypes = [wintypes.HMONITOR, ctypes.POINTER(MONITORINFO)]
    user32.GetMonitorInfoW.restype = wintypes.BOOL
    user32.GetClassNameW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.GetClassNameW.restype = ctypes.c_int
    user32.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
    user32.ClientToScreen.restype = wintypes.BOOL
    user32.GetParent.argtypes = [wintypes.HWND]
    user32.GetParent.restype = wintypes.HWND
    user32.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
    user32.ShowWindow.restype = wintypes.BOOL
    user32.GetClipboardSequenceNumber.argtypes = []
    user32.GetClipboardSequenceNumber.restype = wintypes.DWORD
    user32.OpenClipboard.argtypes = [wintypes.HWND]
    user32.OpenClipboard.restype = wintypes.BOOL
    user32.CloseClipboard.argtypes = []
    user32.CloseClipboard.restype = wintypes.BOOL
    user32.EmptyClipboard.argtypes = []
    user32.EmptyClipboard.restype = wintypes.BOOL
    user32.GetClipboardData.argtypes = [wintypes.UINT]
    user32.GetClipboardData.restype = ctypes.c_void_p
    user32.SetClipboardData.argtypes = [wintypes.UINT, ctypes.c_void_p]
    user32.SetClipboardData.restype = ctypes.c_void_p

    if sys.maxsize > 2**32:
        _get_window_long = user32.GetWindowLongPtrW
        _set_window_long = user32.SetWindowLongPtrW
    else:
        _get_window_long = user32.GetWindowLongW
        _set_window_long = user32.SetWindowLongW
    _get_window_long.argtypes = [wintypes.HWND, ctypes.c_int]
    _get_window_long.restype = LONG_PTR
    _set_window_long.argtypes = [wintypes.HWND, ctypes.c_int, LONG_PTR]
    _set_window_long.restype = LONG_PTR

    kernel32.GetCurrentThreadId.argtypes = []
    kernel32.GetCurrentThreadId.restype = wintypes.DWORD
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.CloseHandle.restype = wintypes.BOOL
    kernel32.QueryFullProcessImageNameW.argtypes = [
        wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD)
    ]
    kernel32.QueryFullProcessImageNameW.restype = wintypes.BOOL
    kernel32.GlobalAlloc.argtypes = [wintypes.UINT, ctypes.c_size_t]
    kernel32.GlobalAlloc.restype = ctypes.c_void_p
    kernel32.GlobalLock.argtypes = [ctypes.c_void_p]
    kernel32.GlobalLock.restype = ctypes.c_void_p
    kernel32.GlobalUnlock.argtypes = [ctypes.c_void_p]
    kernel32.GlobalUnlock.restype = wintypes.BOOL

    def _make_vk_input(vk: int, key_up: bool = False) -> INPUT:
        inp = INPUT()
        inp.type = INPUT_KEYBOARD
        inp.union.ki.wVk = vk
        inp.union.ki.wScan = 0
        inp.union.ki.dwFlags = KEYEVENTF_KEYUP if key_up else 0
        inp.union.ki.time = 0
        inp.union.ki.dwExtraInfo = MAGIC_EXTRA_INFO
        return inp

    def _make_unicode_input(char: str, key_up: bool = False) -> INPUT:
        inp = INPUT()
        inp.type = INPUT_KEYBOARD
        inp.union.ki.wVk = 0
        inp.union.ki.wScan = ord(char)
        inp.union.ki.dwFlags = KEYEVENTF_UNICODE | (KEYEVENTF_KEYUP if key_up else 0)
        inp.union.ki.time = 0
        inp.union.ki.dwExtraInfo = MAGIC_EXTRA_INFO
        return inp

    def send_inputs_atomic(items: List[INPUT]) -> None:
        if not items:
            return
        arr = (INPUT * len(items))(*items)
        user32.SendInput(len(items), arr, ctypes.sizeof(INPUT))

    def _release_shift_prefix() -> Tuple[List[INPUT], List[INPUT]]:
        downs: List[INPUT] = []
        ups: List[INPUT] = []
        for vk in (VK_LSHIFT, VK_RSHIFT):
            if user32.GetAsyncKeyState(vk) & 0x8000:
                ups.append(_make_vk_input(vk, True))
                downs.append(_make_vk_input(vk, False))
        return ups, downs

    def send_replace_and_optional_key(backspaces: int, text: str, trailing_vk: Optional[int] = None) -> None:
        ups, downs = _release_shift_prefix()
        seq: List[INPUT] = []
        seq.extend(ups)
        for _ in range(max(0, backspaces)):
            seq.append(_make_vk_input(VK_BACK, False))
            seq.append(_make_vk_input(VK_BACK, True))
        for ch in text:
            if ord(ch) <= 0xFFFF:
                seq.append(_make_unicode_input(ch, False))
                seq.append(_make_unicode_input(ch, True))
        if trailing_vk is not None:
            seq.append(_make_vk_input(trailing_vk, False))
            seq.append(_make_vk_input(trailing_vk, True))
        seq.extend(downs)
        send_inputs_atomic(seq)

    def send_unicode_chars(text: str) -> None:
        seq: List[INPUT] = []
        for ch in text:
            if ord(ch) <= 0xFFFF:
                seq.append(_make_unicode_input(ch, False))
                seq.append(_make_unicode_input(ch, True))
        send_inputs_atomic(seq)

    def send_single_vk(vk: int) -> None:
        ups, downs = _release_shift_prefix() if vk in (VK_BACK, VK_RETURN) else ([], [])
        send_inputs_atomic(ups + [_make_vk_input(vk, False), _make_vk_input(vk, True)] + downs)

    def send_ctrl_combo(vk: int) -> None:
        ups, _ = _release_shift_prefix()
        send_inputs_atomic(ups + [
            _make_vk_input(VK_LCONTROL, False),
            _make_vk_input(vk, False),
            _make_vk_input(vk, True),
            _make_vk_input(VK_LCONTROL, True),
        ])

    def send_shortcut(method: str) -> None:
        if method == "win_space":
            send_inputs_atomic([
                _make_vk_input(VK_LWIN, False),
                _make_vk_input(VK_SPACE, False),
                _make_vk_input(VK_SPACE, True),
                _make_vk_input(VK_LWIN, True),
            ])
        elif method == "alt_shift":
            send_inputs_atomic([
                _make_vk_input(VK_LMENU, False),
                _make_vk_input(VK_LSHIFT, False),
                _make_vk_input(VK_LSHIFT, True),
                _make_vk_input(VK_LMENU, True),
            ])
        elif method == "grave":
            send_inputs_atomic([
                _make_vk_input(VK_OEM_3, False),
                _make_vk_input(VK_OEM_3, True),
            ])

    def clipboard_read_text() -> Optional[str]:
        for _ in range(5):
            if user32.OpenClipboard(None):
                try:
                    handle = user32.GetClipboardData(CF_UNICODETEXT)
                    if not handle:
                        return None
                    ptr = kernel32.GlobalLock(handle)
                    if not ptr:
                        return None
                    try:
                        return ctypes.wstring_at(ptr)
                    finally:
                        kernel32.GlobalUnlock(handle)
                finally:
                    user32.CloseClipboard()
            time.sleep(0.015)
        return None

    def clipboard_write_text(text: str) -> bool:
        data = text.encode("utf-16-le") + b"\x00\x00"
        for _ in range(5):
            if user32.OpenClipboard(None):
                try:
                    user32.EmptyClipboard()
                    hmem = kernel32.GlobalAlloc(GMEM_MOVEABLE, len(data))
                    if not hmem:
                        return False
                    ptr = kernel32.GlobalLock(hmem)
                    if not ptr:
                        return False
                    ctypes.memmove(ptr, data, len(data))
                    kernel32.GlobalUnlock(hmem)
                    if not user32.SetClipboardData(CF_UNICODETEXT, hmem):
                        return False
                    return True
                finally:
                    user32.CloseClipboard()
            time.sleep(0.015)
        return False

    def is_fullscreen_window(hwnd: Optional[int]) -> bool:
        if not hwnd:
            return False
        cls_buf = ctypes.create_unicode_buffer(128)
        user32.GetClassNameW(hwnd, cls_buf, 128)
        if cls_buf.value in ("Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"):
            return False
        style = _get_window_long(hwnd, GWL_STYLE)
        if style & WS_CAPTION:
            return False
        wrect = wintypes.RECT()
        if not user32.GetWindowRect(hwnd, ctypes.byref(wrect)):
            return False
        mon = user32.MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
        if not mon:
            return False
        mi = MONITORINFO()
        mi.cbSize = ctypes.sizeof(MONITORINFO)
        if not user32.GetMonitorInfoW(mon, ctypes.byref(mi)):
            return False
        mr = mi.rcMonitor
        return (
            wrect.left <= mr.left
            and wrect.top <= mr.top
            and wrect.right >= mr.right
            and wrect.bottom >= mr.bottom
        )

    def get_caret_screen_pos() -> Optional[Tuple[int, int]]:
        hwnd = user32.GetForegroundWindow()
        if not hwnd:
            return None
        pid = wintypes.DWORD(0)
        tid = user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        gti = GUITHREADINFO()
        gti.cbSize = ctypes.sizeof(GUITHREADINFO)
        if tid and user32.GetGUIThreadInfo(tid, ctypes.byref(gti)) and gti.hwndCaret:
            pt = wintypes.POINT(gti.rcCaret.right, gti.rcCaret.bottom)
            if user32.ClientToScreen(gti.hwndCaret, ctypes.byref(pt)):
                if pt.x > 0 and pt.y > 0:
                    return int(pt.x), int(pt.y)
        return None

    def get_foreground_info() -> Tuple[Optional[int], Optional[int], str, str]:
        hwnd = user32.GetForegroundWindow()
        if not hwnd:
            return None, None, "other", ""
        pid = wintypes.DWORD(0)
        tid = user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        focus_hwnd = hwnd

        gti = GUITHREADINFO()
        gti.cbSize = ctypes.sizeof(GUITHREADINFO)
        if tid and user32.GetGUIThreadInfo(tid, ctypes.byref(gti)) and gti.hwndFocus:
            focus_hwnd = gti.hwndFocus

        hkl = user32.GetKeyboardLayout(tid)
        primary = (int(hkl or 0) & 0xFFFF) & 0x03FF
        lang = "th" if primary == 0x1E else ("en" if primary == 0x09 else "other")

        exe_name = ""
        if pid.value:
            hproc = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, pid.value)
            if hproc:
                try:
                    buf_len = wintypes.DWORD(512)
                    buf = ctypes.create_unicode_buffer(512)
                    if kernel32.QueryFullProcessImageNameW(hproc, 0, buf, ctypes.byref(buf_len)):
                        exe_name = os.path.basename(buf.value).lower()
                finally:
                    kernel32.CloseHandle(hproc)
        return hwnd, focus_hwnd, lang, exe_name

    def find_installed_hkl(target_lang: str) -> Optional[int]:
        target_primary = 0x1E if target_lang == "th" else 0x09
        count = user32.GetKeyboardLayoutList(0, None)
        if count > 0:
            arr = (wintypes.HKL * count)()
            user32.GetKeyboardLayoutList(count, arr)
            for item in arr:
                val = int(item or 0)
                if (val & 0x03FF) == target_primary:
                    return val
        lcid_str = "0000041E" if target_lang == "th" else "00000409"
        loaded = user32.LoadKeyboardLayoutW(lcid_str, 1)
        return int(loaded or 0) or None

    def switch_os_layout(target_lang: str, method: str, fallback: str) -> bool:
        hwnd, focus_hwnd, curr_lang, _ = get_foreground_info()
        if curr_lang == target_lang or not hwnd:
            return True
        if method == "auto":
            target_hkl = find_installed_hkl(target_lang)
            if target_hkl:
                if focus_hwnd:
                    user32.PostMessageW(focus_hwnd, WM_INPUTLANGCHANGEREQUEST, 0, target_hkl)
                if focus_hwnd != hwnd:
                    user32.PostMessageW(hwnd, WM_INPUTLANGCHANGEREQUEST, 0, target_hkl)
            time.sleep(0.075)
            _, _, check_lang, _ = get_foreground_info()
            if check_lang == target_lang:
                return True
            if fallback != "none":
                send_shortcut(fallback)
                time.sleep(0.075)
                _, _, check_lang2, _ = get_foreground_info()
                return check_lang2 == target_lang
            return False
        else:
            send_shortcut(method)
            time.sleep(0.075)
            _, _, check_lang, _ = get_foreground_info()
            return check_lang == target_lang

    def make_hwnd_no_activate_overlay(tk_win: tk.Toplevel) -> None:
        try:
            tk_win.update_idletasks()
            hwnd = user32.GetParent(tk_win.winfo_id()) or tk_win.winfo_id()
            ex = _get_window_long(hwnd, GWL_EXSTYLE)
            ex |= WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT | WS_EX_TOPMOST
            _set_window_long(hwnd, GWL_EXSTYLE, ex)
        except Exception:
            pass


# ==============================================================================
# ส่วนที่ 6: KeyboardEngine v2.1 (Zero-Switch + Pre-Screen Shield + Undo)
# ==============================================================================

@dataclass
class WordRecord:
    raw_en: str
    raw_th: str
    current_text: str
    orig_lang: str
    current_lang: str
    trailing_sep: str          # " " | ""
    was_auto_fixed: bool = False


@dataclass
class UndoRecord:
    app: str
    src_lang: str
    target_lang: str
    old_text: str
    new_text: str
    trailing_sep: str
    is_shield: bool = False
    extra_strokes: List[KeyStroke] = field(default_factory=list)


class KeyboardEngine:
    def __init__(self, config: AppConfig, detector: LanguageDetector, ui_queue: queue.Queue) -> None:
        self.config = config
        self.detector = detector
        self.ui_queue = ui_queue

        self.enabled: bool = True
        self._running: bool = False
        self._lock = threading.Lock()

        # บัฟเฟอร์และสถานะ Pre-Screen Shield (อยู่ใน RAM เท่านั้น ไม่บันทึกดิสก์)
        self._strokes: List[KeyStroke] = []
        self._shield_held_count: int = 0   # จำนวนตัวอักษรท้าย _strokes ที่ถูกกักไว้ (ยังไม่แสดงบนจอ!)
        self._buffer_id: int = 0
        self._buffer_lang: str = ""
        self._word_history: List[WordRecord] = []
        self._manual_fix_depth: int = 0
        self._last_autofix: Optional[UndoRecord] = None
        self._session_undo_blacklist: Set[Tuple[str, str, str]] = set()

        self._window_lang_mem: Dict[int, str] = {}
        self._prev_lang_hint: str = ""
        self._last_hwnd: Optional[int] = None
        self._last_key_time: float = 0.0
        self._last_activity_time: float = 0.0
        self._auto_switched_away: bool = False
        self._pending_lang: str = ""
        self._pending_until: float = 0.0
        self._shift_down: Set[int] = set()
        self._per_app_rules: Dict[str, str] = config.parse_per_app_rules()

        self._fast_burst_count: int = 0
        self._burst_suppressed_until: float = 0.0

        self._task_queue: queue.Queue = queue.Queue()
        self._hook_thread: Optional[threading.Thread] = None
        self._worker_thread: Optional[threading.Thread] = None
        self._timer_thread: Optional[threading.Thread] = None
        self._hook_thread_id: int = 0
        self._kb_hook = None
        self._mouse_hook = None
        self._kb_proc = None
        self._mouse_proc = None
        self._last_wall_time: float = time.time()
        self._last_mono_time: float = time.monotonic()

    def reload_config(self) -> None:
        self.detector.reload_dictionaries()
        with self._lock:
            self._per_app_rules = self.config.parse_per_app_rules()

    def start(self) -> None:
        if not IS_WINDOWS or self._running:
            return
        self._running = True
        self._worker_thread = threading.Thread(target=self._worker_loop, daemon=True)
        self._timer_thread = threading.Thread(target=self._timer_loop, daemon=True)
        self._hook_thread = threading.Thread(target=self._hook_loop, daemon=True)
        self._worker_thread.start()
        self._timer_thread.start()
        self._hook_thread.start()

    def stop(self) -> None:
        if not self._running:
            return
        self._running = False
        self._task_queue.put(("quit",))
        if IS_WINDOWS and self._hook_thread_id:
            user32.PostThreadMessageW(self._hook_thread_id, WM_QUIT, 0, 0)
        if self._hook_thread and self._hook_thread.is_alive():
            self._hook_thread.join(timeout=1.5)

    def _restart_hook(self) -> None:
        if not IS_WINDOWS or not self._running:
            return
        old_tid = self._hook_thread_id
        if old_tid:
            user32.PostThreadMessageW(old_tid, WM_QUIT, 0, 0)
        if self._hook_thread and self._hook_thread.is_alive():
            self._hook_thread.join(timeout=1.0)
        self._hook_thread = threading.Thread(target=self._hook_loop, daemon=True)
        self._hook_thread.start()
        self.ui_queue.put(("osd", "กู้คืน Hook หลัง Resume", "info"))

    def toggle_enabled(self) -> bool:
        with self._lock:
            self.enabled = not self.enabled
            self._reset_sentence_locked()
            state = self.enabled
        self.ui_queue.put(("status_toggle", state))
        return state

    def effective_mode(self, exe_name: str) -> str:
        if exe_name and exe_name in self._per_app_rules:
            return self._per_app_rules[exe_name]
        return self.config.mode

    def _reset_buffer_locked(self) -> None:
        self._strokes.clear()
        self._shield_held_count = 0
        self._buffer_lang = ""
        self._buffer_id += 1

    def _reset_sentence_locked(self) -> None:
        self._reset_buffer_locked()
        self._word_history.clear()
        self._manual_fix_depth = 0
        self._last_autofix = None
        self._prev_lang_hint = ""

    def _get_default_lang(self, mode: str) -> Optional[str]:
        if mode == "en_default":
            return "en"
        if mode == "th_default":
            return "th"
        return None

    def _should_monitor_lang(self, mode: str, lang: str) -> bool:
        if lang not in ("en", "th"):
            return False
        if mode in ("ignore", "manual"):
            return False
        if mode == "en_default":
            return lang == "en"
        if mode == "th_default":
            return lang == "th"
        return True

    def _should_shield_th(self, mode: str, lang: str) -> bool:
        """เปิดเกราะกันคำอายเฉพาะตอนแป้นไทยทำงานอยู่ (รวมโหมด en_default เมื่อผู้ใช้ลืมสลับเป็น EN!)"""
        return self.config.sensitive_shield and lang == "th" and mode not in ("ignore", "manual")

    def _is_hotkey_match(self, vk: int) -> bool:
        hk = self.config.hotkey
        if hk == "F8" and vk == VK_F8:
            return True
        if hk == "F9" and vk == VK_F9:
            return True
        if hk == "F10" and vk == VK_F10:
            return True
        if hk == "Pause" and vk == VK_PAUSE:
            return True
        if hk == "Ctrl+Alt+Space" and vk == VK_SPACE:
            ctrl = bool(user32.GetAsyncKeyState(VK_CONTROL) & 0x8000)
            alt = bool(user32.GetAsyncKeyState(VK_MENU) & 0x8000)
            return ctrl and alt
        return False

    def _play_beep(self) -> None:
        if self.config.sound_feedback and winsound is not None:
            try:
                winsound.Beep(920, 35)
            except Exception:
                pass

    def _hook_loop(self) -> None:
        self._hook_thread_id = kernel32.GetCurrentThreadId()
        self._kb_proc = HOOKPROC(self._kb_callback)
        self._mouse_proc = HOOKPROC(self._mouse_callback)

        self._kb_hook = user32.SetWindowsHookExW(WH_KEYBOARD_LL, self._kb_proc, None, 0)
        self._mouse_hook = user32.SetWindowsHookExW(WH_MOUSE_LL, self._mouse_proc, None, 0)

        if not self._kb_hook:
            self.ui_queue.put(("error", "ติดตั้ง Keyboard Hook ไม่สำเร็จ (อาจต้องรันเป็น Administrator)"))

        msg = wintypes.MSG()
        while self._running:
            res = user32.GetMessageW(ctypes.byref(msg), None, 0, 0)
            if res <= 0:
                break
            user32.TranslateMessage(ctypes.byref(msg))
            user32.DispatchMessageW(ctypes.byref(msg))

        if self._kb_hook:
            user32.UnhookWindowsHookEx(self._kb_hook)
            self._kb_hook = None
        if self._mouse_hook:
            user32.UnhookWindowsHookEx(self._mouse_hook)
            self._mouse_hook = None

    def _mouse_callback(self, nCode: int, wParam: int, lParam: int) -> int:
        try:
            if nCode >= 0 and wParam in (WM_LBUTTONDOWN, WM_RBUTTONDOWN, WM_MBUTTONDOWN):
                with self._lock:
                    self._reset_sentence_locked()
        except Exception:
            pass
        return user32.CallNextHookEx(self._mouse_hook, nCode, wParam, lParam)

    def _handle_shift_backspace(self, hwnd: Optional[int], lang: str, exe_name: str) -> bool:
        now = time.monotonic()
        with self._lock:
            if self._last_autofix is not None:
                u = self._last_autofix
                self._last_autofix = None
                extra_len = len(u.extra_strokes)
                extra_restore = convert_strokes(u.extra_strokes, u.src_lang)
                backspaces = len(u.new_text) + len(u.trailing_sep) + extra_len
                restore_text = u.old_text + u.trailing_sep + extra_restore
                self._session_undo_blacklist.add((u.app, u.src_lang, u.old_text.lower()))
                self._reset_buffer_locked()
                self._word_history.clear()
                self._pending_lang = u.src_lang
                self._pending_until = now + 0.45
                self._prev_lang_hint = u.src_lang
                self._task_queue.put((
                    "undo_fix", backspaces, restore_text, u.src_lang,
                    "[Shield]" if u.is_shield else u.new_text,
                    "[คำเดิม]" if u.is_shield else u.old_text,
                    exe_name or "App",
                ))
                return True

            if self._strokes and self._buffer_lang in ("en", "th"):
                src_lang = self._buffer_lang
                target_lang = "th" if src_lang == "en" else "en"
                raw_en = convert_strokes(self._strokes, "en")
                raw_th = convert_strokes(self._strokes, "th")
                old_txt = raw_en if src_lang == "en" else raw_th
                new_txt = raw_th if target_lang == "th" else raw_en
                visible_len = max(0, len(self._strokes) - self._shield_held_count)
                self._word_history.append(WordRecord(raw_en, raw_th, new_txt, src_lang, target_lang, ""))
                if len(self._word_history) > 8:
                    self._word_history.pop(0)
                self._manual_fix_depth = 1
                self._reset_buffer_locked()
                self._pending_lang = target_lang
                self._pending_until = now + 0.45
                self._prev_lang_hint = target_lang
                self._task_queue.put((
                    "manual_fix", visible_len, new_txt, target_lang, old_txt, src_lang, exe_name or "App",
                ))
                return True

            if self._word_history and self._manual_fix_depth < len(self._word_history):
                self._manual_fix_depth += 1
                idx = len(self._word_history) - self._manual_fix_depth
                target_rec = self._word_history[idx]
                old_txt = target_rec.current_text
                new_lang = "th" if target_rec.current_lang == "en" else "en"
                new_txt = target_rec.raw_th if new_lang == "th" else target_rec.raw_en
                backspaces = sum(
                    len(r.current_text) + len(r.trailing_sep) for r in self._word_history[idx:]
                )
                target_rec.current_text = new_txt
                target_rec.current_lang = new_lang
                rebuild = "".join(r.current_text + r.trailing_sep for r in self._word_history[idx:])
                self._pending_lang = new_lang
                self._pending_until = now + 0.45
                self._prev_lang_hint = new_lang
                self._task_queue.put((
                    "manual_fix", backspaces, rebuild, new_lang, old_txt,
                    "en" if new_lang == "th" else "th", exe_name or "App",
                ))
                return True
        return False

    def _kb_callback(self, nCode: int, wParam: int, lParam: int) -> int:
        try:
            if nCode < 0:
                return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

            kb = ctypes.cast(lParam, ctypes.POINTER(KBDLLHOOKSTRUCT)).contents
            vk = int(kb.vkCode)
            is_injected = bool(kb.flags & LLKHF_INJECTED) or (kb.dwExtraInfo == MAGIC_EXTRA_INFO)

            if vk in (VK_LSHIFT, VK_RSHIFT, VK_SHIFT) and not is_injected:
                if wParam in (WM_KEYDOWN, WM_SYSKEYDOWN):
                    self._shift_down.add(vk)
                elif wParam in (WM_KEYUP, WM_SYSKEYUP):
                    self._shift_down.discard(vk)
                return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

            if is_injected or wParam not in (WM_KEYDOWN, WM_SYSKEYDOWN):
                return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

            if self._is_hotkey_match(vk):
                self.toggle_enabled()
                return 1

            if not self.enabled:
                return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

            ctrl = bool(user32.GetAsyncKeyState(VK_CONTROL) & 0x8000)
            alt = bool(user32.GetAsyncKeyState(VK_MENU) & 0x8000)
            win = bool((user32.GetAsyncKeyState(VK_LWIN) & 0x8000) or (user32.GetAsyncKeyState(VK_RWIN) & 0x8000))
            shift_eff = bool(self._shift_down) or bool(user32.GetAsyncKeyState(VK_SHIFT) & 0x8000)

            if ctrl or alt or win:
                with self._lock:
                    self._reset_sentence_locked()
                return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

            hwnd, _, lang, exe_name = get_foreground_info()
            mode = self.effective_mode(exe_name)

            if mode == "ignore" or (self.config.pause_on_fullscreen and is_fullscreen_window(hwnd)):
                with self._lock:
                    self._reset_sentence_locked()
                return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

            if self.config.enable_shift_capslock and vk == VK_CAPITAL and shift_eff:
                with self._lock:
                    self._reset_sentence_locked()
                self._task_queue.put(("fix_selection", exe_name or "App"))
                return 1

            if self.config.enable_shift_backspace and vk == VK_BACK and shift_eff:
                if self._handle_shift_backspace(hwnd, lang, exe_name):
                    return 1
                return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

            now = time.monotonic()

            if self.config.barcode_guard and vk in VK_KEYMAP:
                dt = now - self._last_key_time if self._last_key_time > 0 else 1.0
                if dt < 0.022:
                    self._fast_burst_count += 1
                    if self._fast_burst_count >= 4:
                        self._burst_suppressed_until = now + 0.45
                else:
                    self._fast_burst_count = 0

            with self._lock:
                if hwnd != self._last_hwnd:
                    self._reset_sentence_locked()
                    self._last_hwnd = hwnd
                    if (
                        self.config.per_window_memory
                        and mode == "zero_switch"
                        and hwnd in self._window_lang_mem
                        and lang in ("en", "th")
                        and self._window_lang_mem[hwnd] != lang
                    ):
                        target_mem = self._window_lang_mem[hwnd]
                        self._pending_lang = target_mem
                        self._pending_until = now + 0.35
                        self._task_queue.put(("restore_window_lang", target_mem))
                elif hwnd and lang in ("en", "th") and not self._pending_lang:
                    self._window_lang_mem[hwnd] = lang

                if self._pending_lang and (lang == self._pending_lang or now > self._pending_until):
                    self._pending_lang = ""

                default_lang = self._get_default_lang(mode)
                if default_lang and lang == default_lang and not self._pending_lang:
                    self._auto_switched_away = False

                # คิวกันตัวอักษรตกหล่นระหว่าง OS กำลังสลับภาษา
                if self._pending_lang and lang != self._pending_lang:
                    if vk in VK_KEYMAP:
                        caps_on = bool(user32.GetKeyState(VK_CAPITAL) & 1)
                        stroke = KeyStroke(vk, shift_eff, caps_on)
                        ch = stroke.to_th() if self._pending_lang == "th" else stroke.to_en()
                        self._last_key_time = now
                        self._last_activity_time = now
                        if self._last_autofix is not None:
                            self._last_autofix.extra_strokes.append(stroke)
                        self._task_queue.put(("type_text", ch))
                        return 1
                    elif vk in (VK_SPACE, VK_RETURN, VK_BACK):
                        if vk == VK_RETURN:
                            self._reset_sentence_locked()
                        elif vk == VK_SPACE:
                            self._last_autofix = None
                        self._last_activity_time = now
                        self._task_queue.put(("type_vk", vk))
                        return 1

                # ปุ่ม Backspace: หากมีตัวอักษรที่ Shield กักไว้ ให้ลบออกจาก RAM ก่อน!
                if vk == VK_BACK:
                    self._last_key_time = now
                    self._last_activity_time = now
                    self._manual_fix_depth = 0
                    if self._shield_held_count > 0 and self._strokes:
                        self._strokes.pop()
                        self._shield_held_count -= 1
                        self._buffer_id += 1
                        return 1
                    if self._strokes:
                        self._strokes.pop()
                        self._buffer_id += 1
                    else:
                        self._word_history.clear()
                        self._last_autofix = None
                    return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

                if vk in (VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_HOME, VK_END, VK_DELETE, VK_PRIOR, VK_NEXT, VK_TAB, VK_ESCAPE):
                    self._reset_sentence_locked()
                    return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

                # เมื่อกด Space / Enter
                if vk in (VK_SPACE, VK_RETURN):
                    self._last_activity_time = now
                    self._manual_fix_depth = 0

                    # หากยังมีตัวอักษรที่ Shield กักไว้ใน RAM
                    if self._shield_held_count > 0 and self._strokes:
                        if self.config.shield_action_on_end == "convert_en":
                            en_text = convert_strokes(self._strokes, "en")
                            th_raw = convert_strokes(self._strokes, "th")
                            vis_len = max(0, len(self._strokes) - self._shield_held_count)
                            self._reset_buffer_locked()
                            self._pending_lang = "en"
                            self._pending_until = now + 0.50
                            self._prev_lang_hint = "en" if vk == VK_SPACE else ""
                            if hwnd:
                                self._window_lang_mem[hwnd] = "en"
                            self._last_autofix = UndoRecord(
                                exe_name or "", "th", "en", th_raw, en_text,
                                " " if vk == VK_SPACE else "", is_shield=True,
                            ) if vk == VK_SPACE else None
                            self._task_queue.put((
                                "shield_fix", vis_len, en_text, vk, exe_name or "Active App",
                            ))
                            return 1
                        else:
                            held_txt = convert_strokes(self._strokes[-self._shield_held_count:], "th")
                            self._reset_buffer_locked()
                            self._task_queue.put(("flush_text_and_vk", held_txt, vk))
                            return 1

                    in_burst = now < self._burst_suppressed_until
                    if (
                        not in_burst
                        and self._strokes
                        and self._buffer_lang == lang
                        and self._should_monitor_lang(mode, lang)
                    ):
                        en_raw = convert_strokes(self._strokes, "en")
                        th_raw = convert_strokes(self._strokes, "th")
                        old_raw = en_raw if lang == "en" else th_raw
                        if (exe_name or "", lang, old_raw.lower()) not in self._session_undo_blacklist:
                            res = self.detector.evaluate_strokes(
                                self._strokes, lang, is_boundary=True, prev_lang_hint=self._prev_lang_hint
                            )
                            if res.should_switch:
                                old_count = len(self._strokes)
                                new_text = res.th_text if res.target_lang == "th" else res.en_text
                                target_lang = res.target_lang
                                retro_note = ""
                                if self.config.retro_fix_prev and self._word_history:
                                    prev = self._word_history[-1]
                                    if (
                                        not prev.was_auto_fixed
                                        and prev.current_lang == lang
                                        and prev.trailing_sep == " "
                                        and len(prev.raw_en) <= 3
                                    ):
                                        pr = self.detector.evaluate(
                                            prev.raw_en, prev.raw_th, lang, is_boundary=True, force_min_chars=2
                                        )
                                        if pr.should_switch and pr.target_lang == target_lang:
                                            prev_old = prev.current_text
                                            prev_new = prev.raw_th if target_lang == "th" else prev.raw_en
                                            old_count += len(prev_old) + 1
                                            old_raw = f"{prev_old} {old_raw}"
                                            new_text = f"{prev_new} {new_text}"
                                            prev.current_text = prev_new
                                            prev.current_lang = target_lang
                                            prev.was_auto_fixed = True
                                            retro_note = " (รวมย้อนแก้คำสั้น)"

                                self._reset_buffer_locked()
                                self._prev_lang_hint = target_lang
                                if hwnd:
                                    self._window_lang_mem[hwnd] = target_lang

                                if vk == VK_SPACE:
                                    self._word_history.append(
                                        WordRecord(en_raw, th_raw, new_text.split(" ")[-1], lang, target_lang, " ", True)
                                    )
                                    if len(self._word_history) > 8:
                                        self._word_history.pop(0)
                                    self._last_autofix = UndoRecord(
                                        exe_name or "", lang, target_lang, old_raw, new_text, " ",
                                        is_shield=(res.confidence == "shield"),
                                    )
                                else:
                                    self._word_history.clear()
                                    self._last_autofix = None
                                    self._prev_lang_hint = ""

                                return_back = False
                                if default_lang and target_lang != default_lang:
                                    if vk == VK_RETURN and self.config.return_on_enter:
                                        return_back = True
                                    elif vk == VK_SPACE and self.config.return_on_space:
                                        return_back = True
                                    else:
                                        self._auto_switched_away = True
                                        self._pending_lang = target_lang
                                        self._pending_until = now + 0.45
                                elif mode == "zero_switch":
                                    self._pending_lang = target_lang
                                    self._pending_until = now + 0.45

                                if res.confidence == "shield":
                                    self._task_queue.put((
                                        "shield_fix", old_count, new_text, vk, (exe_name or "Active App") + retro_note,
                                    ))
                                else:
                                    self._task_queue.put((
                                        "fix_and_switch", old_count, new_text, vk, target_lang,
                                        return_back, default_lang, old_raw, lang,
                                        (exe_name or "Active App") + retro_note,
                                    ))
                                return 1

                        self._word_history.append(
                            WordRecord(en_raw, th_raw, old_raw, lang, lang, " " if vk == VK_SPACE else "")
                        )
                        if len(self._word_history) > 8:
                            self._word_history.pop(0)
                        _, _, ee, _ = self.detector.score_english(en_raw)
                        ts, ti, _ = self.detector.score_thai(th_raw)
                        if lang == "en" and ee:
                            self._prev_lang_hint = "en"
                        elif lang == "th" and ts >= 5.0 and not ti:
                            self._prev_lang_hint = "th"

                    if vk == VK_RETURN:
                        self._reset_sentence_locked()
                    else:
                        self._reset_buffer_locked()
                        self._last_autofix = None

                    if default_lang and lang != default_lang:
                        allow_ret = (not self.config.return_only_if_auto) or self._auto_switched_away
                        if allow_ret and (
                            (vk == VK_RETURN and self.config.return_on_enter)
                            or (vk == VK_SPACE and self.config.return_on_space)
                        ):
                            self._auto_switched_away = False
                            self._pending_lang = default_lang
                            self._pending_until = now + 0.4
                            self._task_queue.put(("return_default", default_lang))
                    return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

                # ปุ่มพิมพ์ตัวอักษรปกติ
                if vk in VK_KEYMAP:
                    caps_on = bool(user32.GetKeyState(VK_CAPITAL) & 1)
                    self._last_key_time = now
                    self._last_activity_time = now
                    self._manual_fix_depth = 0

                    if self._buffer_lang and self._buffer_lang != lang:
                        self._reset_buffer_locked()

                    stroke = KeyStroke(vk, shift_eff, caps_on)
                    monitor_word = self._should_monitor_lang(mode, lang)
                    shield_active = self._should_shield_th(mode, lang)

                    if (monitor_word or shield_active) and (now >= self._burst_suppressed_until):
                        if len(self._strokes) >= 48:
                            self._reset_buffer_locked()

                        # ชั้นที่ 1: หากมีตัวอักษรที่ Shield กักไว้ใน RAM -> ตัดสินจากปุ่มถัดไปทันที!
                        if self._shield_held_count > 0 and lang == "th":
                            base_th = convert_strokes(self._strokes, "th")
                            allowed = self.detector.get_shield_allowed(base_th) or set()
                            next_th_ch = stroke.to_th()
                            self._strokes.append(stroke)
                            self._buffer_id += 1

                            if next_th_ch in allowed:
                                # ผู้ใช้พิมพ์คำไทยจริง (เช่น บ สำหรับ "หีบ") -> ปล่อยตัวที่กักไว้พร้อมตัวใหม่ทันที
                                release_txt = convert_strokes(
                                    self._strokes[-(self._shield_held_count + 1) :], "th"
                                )
                                self._shield_held_count = 0
                                self._task_queue.put(("type_text", release_txt))
                                return 1
                            else:
                                # เป็นคำอังกฤษแน่นอน (เช่น super/select/server/submit) -> สลับ EN ทันที!
                                vis_len = max(0, (len(self._strokes) - 1) - self._shield_held_count)
                                en_text = convert_strokes(self._strokes, "en")
                                th_raw = convert_strokes(self._strokes, "th")
                                self._reset_buffer_locked()
                                self._pending_lang = "en"
                                self._pending_until = now + 0.50
                                self._prev_lang_hint = "en"
                                if hwnd:
                                    self._window_lang_mem[hwnd] = "en"
                                if default_lang and default_lang != "en":
                                    self._auto_switched_away = True
                                self._last_autofix = UndoRecord(
                                    exe_name or "", "th", "en", th_raw, en_text, "", is_shield=True,
                                )
                                self._task_queue.put((
                                    "shield_fix", vis_len, en_text, None, exe_name or "Active App",
                                ))
                                return 1

                        self._buffer_lang = lang
                        self._strokes.append(stroke)
                        self._buffer_id += 1

                        # ชั้นที่ 2: ดักจับและกักตัวอักษรสุดท้ายไว้ใน RAM *ก่อน* ขึ้นจอ!
                        if shield_active:
                            curr_th = convert_strokes(self._strokes, "th")
                            if self.detector.get_shield_allowed(curr_th) is not None:
                                self._shield_held_count = 1
                                return 1

                        # ชั้นที่ 3: แก้กลางคำอัตโนมัติ (Zero-Switch)
                        if monitor_word and self.config.midword_autofix:
                            en_raw = convert_strokes(self._strokes, "en")
                            th_raw = convert_strokes(self._strokes, "th")
                            old_raw = en_raw if lang == "en" else th_raw
                            if (exe_name or "", lang, old_raw.lower()) not in self._session_undo_blacklist:
                                res = self.detector.evaluate_strokes(
                                    self._strokes, lang, is_boundary=False, prev_lang_hint=self._prev_lang_hint
                                )
                                if res.should_switch:
                                    backspaces = len(self._strokes) - 1
                                    new_text = res.th_text if res.target_lang == "th" else res.en_text
                                    target_lang = res.target_lang
                                    retro_note = ""

                                    if self.config.retro_fix_prev and self._word_history:
                                        prev = self._word_history[-1]
                                        if (
                                            not prev.was_auto_fixed
                                            and prev.current_lang == lang
                                            and prev.trailing_sep == " "
                                            and len(prev.raw_en) <= 3
                                        ):
                                            pr = self.detector.evaluate(
                                                prev.raw_en, prev.raw_th, lang, is_boundary=True, force_min_chars=2
                                            )
                                            if pr.should_switch and pr.target_lang == target_lang:
                                                prev_old = prev.current_text
                                                prev_new = prev.raw_th if target_lang == "th" else prev.raw_en
                                                backspaces += len(prev_old) + 1
                                                old_raw = f"{prev_old} {old_raw}"
                                                new_text = f"{prev_new} {new_text}"
                                                prev.current_text = prev_new
                                                prev.current_lang = target_lang
                                                prev.was_auto_fixed = True
                                                retro_note = " (ย้อนแก้คำสั้น)"

                                    self._reset_buffer_locked()
                                    self._pending_lang = target_lang
                                    self._pending_until = now + 0.50
                                    self._prev_lang_hint = target_lang
                                    if hwnd:
                                        self._window_lang_mem[hwnd] = target_lang
                                    if default_lang and target_lang != default_lang:
                                        self._auto_switched_away = True
                                    self._last_autofix = UndoRecord(
                                        exe_name or "", lang, target_lang, old_raw, new_text, "",
                                        is_shield=(res.confidence == "shield"),
                                    )
                                    if res.confidence == "shield":
                                        self._task_queue.put((
                                            "shield_fix", backspaces, new_text, None, (exe_name or "Active App") + retro_note,
                                        ))
                                    else:
                                        self._task_queue.put((
                                            "fix_and_switch", backspaces, new_text, None, target_lang,
                                            False, default_lang, old_raw, lang,
                                            (exe_name or "Active App") + retro_note,
                                        ))
                                    return 1

        except Exception:
            pass

        return user32.CallNextHookEx(self._kb_hook, nCode, wParam, lParam)

    def _timer_loop(self) -> None:
        while self._running:
            time.sleep(0.08)

            wall_now = time.time()
            mono_now = time.monotonic()
            if ((wall_now - self._last_wall_time) - (mono_now - self._last_mono_time)) > 4.0 and IS_WINDOWS:
                self._last_wall_time = wall_now
                self._last_mono_time = mono_now
                self._restart_hook()
                continue
            self._last_wall_time = wall_now
            self._last_mono_time = mono_now

            if not self.enabled:
                continue

            now = mono_now

            # จัดการตัวอักษรที่ Shield กักไว้หากผู้ใช้หยุดพิมพ์ค้างนานเกิน shield_idle_ms
            shield_idle_s = max(0.6, self.config.shield_idle_ms / 1000.0)
            shield_cand = None
            with self._lock:
                if self._shield_held_count > 0 and self._strokes and (now - self._last_key_time) >= shield_idle_s:
                    shield_cand = (self._buffer_id, list(self._strokes), self._shield_held_count)

            if shield_cand:
                buf_id, strokes_copy, held_cnt = shield_cand
                hwnd, _, live_lang, exe_name = get_foreground_info()
                with self._lock:
                    if self._buffer_id == buf_id and self._shield_held_count > 0:
                        if self.config.shield_action_on_end == "convert_en":
                            vis_len = max(0, len(strokes_copy) - held_cnt)
                            en_text = convert_strokes(strokes_copy, "en")
                            th_raw = convert_strokes(strokes_copy, "th")
                            self._reset_buffer_locked()
                            self._pending_lang = "en"
                            self._pending_until = now + 0.50
                            self._prev_lang_hint = "en"
                            if hwnd:
                                self._window_lang_mem[hwnd] = "en"
                            self._last_autofix = UndoRecord(
                                exe_name or "", "th", "en", th_raw, en_text, "", is_shield=True,
                            )
                            self._task_queue.put(("shield_fix", vis_len, en_text, None, exe_name or "Active App"))
                        else:
                            held_txt = convert_strokes(strokes_copy[-held_cnt:], "th")
                            self._reset_buffer_locked()
                            self._task_queue.put(("type_text", held_txt))
                continue

            idle_threshold = max(0.30, self.config.word_idle_ms / 1000.0)
            candidate = None
            with self._lock:
                if (
                    self._strokes
                    and self._shield_held_count == 0
                    and now >= self._burst_suppressed_until
                    and (now - self._last_key_time) >= idle_threshold
                ):
                    candidate = (self._buffer_id, list(self._strokes), self._buffer_lang)

            if candidate:
                buf_id, strokes_copy, buf_lang = candidate
                hwnd, _, live_lang, exe_name = get_foreground_info()
                mode = self.effective_mode(exe_name)
                if (
                    live_lang == buf_lang
                    and self._should_monitor_lang(mode, buf_lang)
                    and not (self.config.pause_on_fullscreen and is_fullscreen_window(hwnd))
                ):
                    en_raw = convert_strokes(strokes_copy, "en")
                    th_raw = convert_strokes(strokes_copy, "th")
                    old_raw = en_raw if buf_lang == "en" else th_raw
                    if (exe_name or "", buf_lang, old_raw.lower()) not in self._session_undo_blacklist:
                        res = self.detector.evaluate_strokes(
                            strokes_copy, buf_lang, is_boundary=True, prev_lang_hint=self._prev_lang_hint
                        )
                        if res.should_switch:
                            with self._lock:
                                if self._buffer_id == buf_id:
                                    default_lang = self._get_default_lang(mode)
                                    new_text = res.th_text if res.target_lang == "th" else res.en_text
                                    target_lang = res.target_lang
                                    self._reset_buffer_locked()
                                    self._pending_lang = target_lang
                                    self._pending_until = now + 0.45
                                    self._prev_lang_hint = target_lang
                                    if hwnd:
                                        self._window_lang_mem[hwnd] = target_lang
                                    if default_lang and target_lang != default_lang:
                                        self._auto_switched_away = True
                                    self._last_autofix = UndoRecord(
                                        exe_name or "", buf_lang, target_lang, old_raw, new_text, "",
                                        is_shield=(res.confidence == "shield"),
                                    )
                                    if res.confidence == "shield":
                                        self._task_queue.put((
                                            "shield_fix", len(strokes_copy), new_text, None, exe_name or "Active App",
                                        ))
                                    else:
                                        self._task_queue.put((
                                            "fix_and_switch", len(strokes_copy), new_text, None,
                                            target_lang, False, default_lang, old_raw, buf_lang,
                                            exe_name or "Active App",
                                        ))

            if self.config.return_on_idle:
                hwnd, _, live_lang, exe_name = get_foreground_info()
                mode = self.effective_mode(exe_name)
                default_lang = self._get_default_lang(mode)
                if default_lang and live_lang in ("en", "th") and live_lang != default_lang:
                    with self._lock:
                        allow_ret = (not self.config.return_only_if_auto) or self._auto_switched_away
                        idle_dur = now - self._last_activity_time
                        no_active_buf = not self._strokes
                    if allow_ret and no_active_buf and self._last_activity_time > 0 and idle_dur >= self.config.return_idle_sec:
                        with self._lock:
                            self._auto_switched_away = False
                            self._pending_lang = default_lang
                            self._pending_until = now + 0.4
                            self._last_activity_time = now
                        self._task_queue.put(("return_default", default_lang))

    def _worker_loop(self) -> None:
        while self._running:
            try:
                task = self._task_queue.get(timeout=0.25)
            except queue.Empty:
                continue

            kind = task[0]
            if kind == "quit":
                break

            try:
                if kind == "type_text":
                    send_unicode_chars(task[1])

                elif kind == "type_vk":
                    send_single_vk(task[1])

                elif kind == "flush_text_and_vk":
                    send_replace_and_optional_key(0, task[1], task[2])

                elif kind == "restore_window_lang":
                    switch_os_layout(task[1], self.config.switch_method, self.config.fallback_shortcut)
                    with self._lock:
                        self._pending_lang = ""

                elif kind == "shield_fix":
                    _, backspaces, new_text, trailing_vk, app_name = task
                    send_replace_and_optional_key(backspaces, new_text, trailing_vk)
                    ok = switch_os_layout("en", self.config.switch_method, self.config.fallback_shortcut)
                    with self._lock:
                        if ok:
                            self._pending_lang = ""
                    self._play_beep()
                    # ปิดบังคำต้องห้ามใน Mini OSD และตารางประวัติอย่างมิดชิด!
                    self.ui_queue.put(("osd", f"🛡 แปลงคำเสี่ยง → {new_text}  [EN]", "green"))
                    self.ui_queue.put((
                        "fixed",
                        {
                            "time": time.strftime("%H:%M:%S"),
                            "from_text": "[Shield กักไว้]",
                            "to_text": new_text,
                            "dir": "SHIELD→EN",
                            "app": app_name,
                            "returned": False,
                            "type": "SHIELD",
                        },
                    ))

                elif kind == "fix_and_switch":
                    (
                        _, backspaces, new_text, trailing_vk, target_lang,
                        return_back, default_lang, old_text, src_lang, app_name,
                    ) = task
                    send_replace_and_optional_key(backspaces, new_text, trailing_vk)
                    final_lang = default_lang if (return_back and default_lang) else target_lang
                    ok = switch_os_layout(final_lang, self.config.switch_method, self.config.fallback_shortcut)
                    with self._lock:
                        if ok:
                            self._pending_lang = ""
                        if return_back:
                            self._auto_switched_away = False

                    self._play_beep()
                    osd_txt = f"{old_text} → {new_text}  [{final_lang.upper()}]"
                    self.ui_queue.put(("osd", osd_txt, "green"))
                    self.ui_queue.put((
                        "fixed",
                        {
                            "time": time.strftime("%H:%M:%S"),
                            "from_text": old_text,
                            "to_text": new_text,
                            "dir": f"{src_lang.upper()}→{target_lang.upper()}",
                            "app": app_name,
                            "returned": return_back,
                            "type": "AUTO",
                        },
                    ))

                elif kind == "undo_fix":
                    _, backspaces, restore_text, restore_lang, from_txt, to_txt, app_name = task
                    send_replace_and_optional_key(backspaces, restore_text, None)
                    switch_os_layout(restore_lang, self.config.switch_method, self.config.fallback_shortcut)
                    with self._lock:
                        self._pending_lang = ""
                    self.ui_queue.put(("osd", f"↩ ย้อนกลับ: {from_txt} → {to_txt}", "amber"))
                    self.ui_queue.put((
                        "fixed",
                        {
                            "time": time.strftime("%H:%M:%S"),
                            "from_text": from_txt,
                            "to_text": to_txt,
                            "dir": f"UNDO→{restore_lang.upper()}",
                            "app": app_name,
                            "returned": False,
                            "type": "UNDO",
                        },
                    ))

                elif kind == "manual_fix":
                    _, backspaces, new_text, target_lang, old_text, src_lang, app_name = task
                    send_replace_and_optional_key(backspaces, new_text, None)
                    switch_os_layout(target_lang, self.config.switch_method, self.config.fallback_shortcut)
                    with self._lock:
                        self._pending_lang = ""
                    self._play_beep()
                    self.ui_queue.put(("osd", f"{old_text} → {new_text} [{target_lang.upper()}]", "info"))
                    self.ui_queue.put((
                        "fixed",
                        {
                            "time": time.strftime("%H:%M:%S"),
                            "from_text": old_text,
                            "to_text": new_text,
                            "dir": f"MAN:{src_lang.upper()}→{target_lang.upper()}",
                            "app": app_name,
                            "returned": False,
                            "type": "MANUAL",
                        },
                    ))

                elif kind == "fix_selection":
                    app_name = task[1]
                    old_clip = clipboard_read_text()
                    seq_before = user32.GetClipboardSequenceNumber()
                    send_ctrl_combo(VK_C)
                    time.sleep(0.08)
                    if user32.GetClipboardSequenceNumber() != seq_before:
                        selected = clipboard_read_text() or ""
                        if selected.strip():
                            converted, target_lang = convert_selection_text(selected)
                            if clipboard_write_text(converted):
                                send_ctrl_combo(VK_V)
                                time.sleep(0.09)
                                switch_os_layout(target_lang, self.config.switch_method, self.config.fallback_shortcut)
                                if old_clip is not None:
                                    clipboard_write_text(old_clip)
                                self.ui_queue.put(("osd", f"แก้ข้อความที่เลือก → [{target_lang.upper()}]", "info"))
                                self.ui_queue.put((
                                    "fixed",
                                    {
                                        "time": time.strftime("%H:%M:%S"),
                                        "from_text": selected[:28],
                                        "to_text": converted[:28],
                                        "dir": f"SEL→{target_lang.upper()}",
                                        "app": app_name,
                                        "returned": False,
                                        "type": "SELECT",
                                    },
                                ))

                elif kind == "return_default":
                    target_lang = task[1]
                    switch_os_layout(target_lang, self.config.switch_method, self.config.fallback_shortcut)
                    self.ui_queue.put(("osd", f"↩ กลับภาษาหลัก [{target_lang.upper()}]", "info"))
                    self.ui_queue.put(("returned_default", target_lang))

            except Exception as exc:
                self.ui_queue.put(("error", f"เกิดข้อผิดพลาด: {exc}"))


# ==============================================================================
# ส่วนที่ 7: Mini OSD (ป้ายแจ้งเตือนจิ๋วแบบไม่แย่งโฟกัส)
# ==============================================================================

COLORS = {
    "bg": "#0F172A",
    "card": "#1E293B",
    "card_alt": "#263349",
    "border": "#334155",
    "text": "#F1F5F9",
    "muted": "#94A3B8",
    "accent": "#38BDF8",
    "accent_dark": "#0284C7",
    "green": "#10B981",
    "green_bg": "#064E3B",
    "amber": "#F59E0B",
    "red": "#F43F5E",
}


class MiniOSD:
    def __init__(self, root: tk.Tk, font_family: str) -> None:
        self.root = root
        self._hide_job: Optional[str] = None
        self.win = tk.Toplevel(root)
        self.win.overrideredirect(True)
        self.win.attributes("-topmost", True)
        try:
            self.win.attributes("-alpha", 0.92)
        except Exception:
            pass
        self.win.configure(bg=COLORS["accent"])
        frame = tk.Frame(self.win, bg=COLORS["bg"], padx=12, pady=6)
        frame.pack(padx=1, pady=1)
        self.lbl = tk.Label(
            frame, text="", font=(font_family, 10, "bold"),
            fg=COLORS["green"], bg=COLORS["bg"],
        )
        self.lbl.pack()
        self.win.withdraw()
        if IS_WINDOWS:
            make_hwnd_no_activate_overlay(self.win)

    def show(self, message: str, tone: str, mode: str) -> None:
        if mode == "off":
            return
        tone_color = {
            "green": COLORS["green"],
            "amber": COLORS["amber"],
            "info": COLORS["accent"],
            "red": COLORS["red"],
        }.get(tone, COLORS["text"])
        self.lbl.config(text=message, fg=tone_color)
        self.win.configure(bg=tone_color)
        self.win.update_idletasks()

        w = self.win.winfo_reqwidth()
        h = self.win.winfo_reqheight()
        sw = self.root.winfo_screenwidth()
        sh = self.root.winfo_screenheight()

        x, y = sw - w - 24, sh - h - 68
        if mode == "caret" and IS_WINDOWS:
            pos = get_caret_screen_pos()
            if pos:
                cx, cy = pos
                x = max(12, min(sw - w - 12, cx + 8))
                y = max(12, min(sh - h - 48, cy + 8))

        self.win.geometry(f"{w}x{h}+{x}+{y}")
        if IS_WINDOWS:
            hwnd = user32.GetParent(self.win.winfo_id()) or self.win.winfo_id()
            user32.ShowWindow(hwnd, SW_SHOWNOACTIVATE)
        else:
            self.win.deiconify()

        if self._hide_job is not None:
            self.root.after_cancel(self._hide_job)
        self._hide_job = self.root.after(1650, self.hide)

    def hide(self) -> None:
        if IS_WINDOWS:
            hwnd = user32.GetParent(self.win.winfo_id()) or self.win.winfo_id()
            user32.ShowWindow(hwnd, SW_HIDE)
        else:
            self.win.withdraw()


# ==============================================================================
# ส่วนที่ 8: หน้าต่างโปรแกรมเดสก์ท็อป (Modern Dark Slate Tkinter UI)
# ==============================================================================

class SmartLangSwitcherApp:
    def __init__(self) -> None:
        self.config = AppConfig()
        self.config.load()
        self.detector = LanguageDetector(self.config)
        self.ui_queue: queue.Queue = queue.Queue()
        self.engine = KeyboardEngine(self.config, self.detector, self.ui_queue)

        if IS_WINDOWS:
            try:
                ctypes.windll.shcore.SetProcessDpiAwareness(1)
            except Exception:
                try:
                    ctypes.windll.user32.SetProcessDPIAware()
                except Exception:
                    pass

        self.root = tk.Tk()
        self.root.title("Smart Lang Switcher v2.1 — Pre-Screen Shield TH ↔ EN")
        self.root.geometry("980x760")
        self.root.minsize(880, 680)
        self.root.configure(bg=COLORS["bg"])

        self.font_family = "Leelawadee UI" if IS_WINDOWS else "TkDefaultFont"
        self.fix_count = 0
        self.shield_count = 0

        # ตัวแปรควบคุม
        self.var_mode = tk.StringVar(value=self.config.mode)
        self.var_shield = tk.BooleanVar(value=self.config.sensitive_shield)
        self.var_shield_end = tk.StringVar(value=self.config.shield_action_on_end)
        self.var_midword = tk.BooleanVar(value=self.config.midword_autofix)
        self.var_retro = tk.BooleanVar(value=self.config.retro_fix_prev)
        self.var_win_mem = tk.BooleanVar(value=self.config.per_window_memory)
        self.var_fullscreen = tk.BooleanVar(value=self.config.pause_on_fullscreen)
        self.var_barcode = tk.BooleanVar(value=self.config.barcode_guard)
        self.var_code = tk.BooleanVar(value=self.config.code_guard)
        self.var_osd = tk.StringVar(value=self.config.osd_mode)
        self.var_shift_bs = tk.BooleanVar(value=self.config.enable_shift_backspace)
        self.var_shift_caps = tk.BooleanVar(value=self.config.enable_shift_capslock)
        self.var_min_chars = tk.IntVar(value=self.config.min_chars)
        self.var_word_idle = tk.IntVar(value=self.config.word_idle_ms)
        self.var_ret_enter = tk.BooleanVar(value=self.config.return_on_enter)
        self.var_ret_space = tk.BooleanVar(value=self.config.return_on_space)
        self.var_ret_idle = tk.BooleanVar(value=self.config.return_on_idle)
        self.var_ret_sec = tk.DoubleVar(value=self.config.return_idle_sec)
        self.var_ret_only_auto = tk.BooleanVar(value=self.config.return_only_if_auto)
        self.var_switch_method = tk.StringVar(value=self.config.switch_method)
        self.var_fallback = tk.StringVar(value=self.config.fallback_shortcut)
        self.var_hotkey = tk.StringVar(value=self.config.hotkey)
        self.var_sound = tk.BooleanVar(value=self.config.sound_feedback)

        self._setup_styles()
        self._build_header()
        self._build_tabs()
        self._build_toast_bar()
        self.osd = MiniOSD(self.root, self.font_family)

        if IS_WINDOWS:
            self.engine.start()
        else:
            self.show_toast("ตรวจพบระบบที่ไม่ใช่ Windows — เปิดแท็บจำลองการพิมพ์ & Benchmark เพื่อทดสอบเกราะกันคำอายได้ทันที", "amber")

        self.root.protocol("WM_DELETE_WINDOW", self._on_close)
        self.root.after(100, self._poll_updates)
        self._run_simulation()
        self._refresh_dict_stats()

    def _setup_styles(self) -> None:
        style = ttk.Style(self.root)
        try:
            style.theme_use("clam")
        except Exception:
            pass
        style.configure("TFrame", background=COLORS["bg"])
        style.configure("TNotebook", background=COLORS["bg"], borderwidth=0)
        style.configure(
            "TNotebook.Tab", background=COLORS["card"], foreground=COLORS["muted"],
            padding=(18, 9), font=(self.font_family, 10, "bold"), borderwidth=0,
        )
        style.map(
            "TNotebook.Tab",
            background=[("selected", COLORS["accent_dark"]), ("active", COLORS["card_alt"])],
            foreground=[("selected", "#FFFFFF"), ("active", COLORS["text"])],
        )
        style.configure(
            "Treeview", background=COLORS["card_alt"], foreground=COLORS["text"],
            fieldbackground=COLORS["card_alt"], rowheight=27, borderwidth=0,
            font=(self.font_family, 9),
        )
        style.configure(
            "Treeview.Heading", background=COLORS["card"], foreground=COLORS["accent"],
            font=(self.font_family, 9, "bold"), borderwidth=0,
        )
        style.map("Treeview", background=[("selected", COLORS["accent_dark"])])
        style.configure(
            "TCombobox", fieldbackground=COLORS["card_alt"], background=COLORS["card_alt"],
            foreground=COLORS["text"], arrowcolor=COLORS["accent"],
        )

    def _build_header(self) -> None:
        hdr = tk.Frame(self.root, bg=COLORS["card"], height=78, padx=20, pady=12)
        hdr.pack(fill="x")
        hdr.pack_propagate(False)

        left = tk.Frame(hdr, bg=COLORS["card"])
        left.pack(side="left", fill="y")
        tk.Label(
            left, text="Smart Lang Switcher v2.1",
            font=(self.font_family, 16, "bold"), fg=COLORS["text"], bg=COLORS["card"],
        ).pack(anchor="w")
        tk.Label(
            left, text="Zero-Switch TH ↔ EN + Pre-Screen Shield กักคำเสี่ยงไม่ให้ขึ้นจอ/โปรเจกเตอร์แม้แต่เฟรมเดียว",
            font=(self.font_family, 9), fg=COLORS["muted"], bg=COLORS["card"],
        ).pack(anchor="w")

        right = tk.Frame(hdr, bg=COLORS["card"])
        right.pack(side="right", fill="y")
        badges = tk.Frame(right, bg=COLORS["card"])
        badges.pack(side="left", padx=(0, 10))

        self.lbl_curr_lang = tk.Label(
            badges, text="LAYOUT: --", font=(self.font_family, 9, "bold"),
            fg=COLORS["accent"], bg=COLORS["card_alt"], padx=10, pady=4,
        )
        self.lbl_curr_lang.pack(side="left", padx=3)

        self.lbl_caps = tk.Label(
            badges, text="CAPS", font=(self.font_family, 8, "bold"),
            fg="#0F172A", bg=COLORS["amber"], padx=8, pady=4,
        )

        self.btn_toggle = tk.Button(
            right,
            text=f"● กำลังทำงาน ({self.config.hotkey})" if IS_WINDOWS else "○ โหมดทดสอบ (Non-Windows)",
            font=(self.font_family, 10, "bold"),
            fg="#FFFFFF", bg=COLORS["green"] if IS_WINDOWS else COLORS["border"],
            activebackground="#059669", activeforeground="#FFFFFF",
            relief="flat", padx=16, pady=8, cursor="hand2",
            command=self._on_toggle_btn,
        )
        self.btn_toggle.pack(side="left", pady=4)

    def _build_tabs(self) -> None:
        container = tk.Frame(self.root, bg=COLORS["bg"], padx=16, pady=10)
        container.pack(fill="both", expand=True)

        self.notebook = ttk.Notebook(container)
        self.notebook.pack(fill="both", expand=True)

        tab_dash = tk.Frame(self.notebook, bg=COLORS["bg"], padx=4, pady=8)
        tab_sim = tk.Frame(self.notebook, bg=COLORS["bg"], padx=4, pady=8)
        tab_dict = tk.Frame(self.notebook, bg=COLORS["bg"], padx=4, pady=8)

        self.notebook.add(tab_dash, text="  ควบคุมหลัก & เกราะกันคำอาย  ")
        self.notebook.add(tab_sim, text="  จำลองการพิมพ์ & Benchmark  ")
        self.notebook.add(tab_dict, text="  คลังคำ 60k+ • Shield • กฎแอป  ")

        self._build_dashboard_tab(tab_dash)
        self._build_simulator_tab(tab_sim)
        self._build_dict_tab(tab_dict)

    def _make_card(self, parent: tk.Widget, title: str) -> tk.Frame:
        outer = tk.Frame(parent, bg=COLORS["card"], highlightbackground=COLORS["border"], highlightthickness=1)
        tk.Label(
            outer, text=title, font=(self.font_family, 10, "bold"),
            fg=COLORS["accent"], bg=COLORS["card"], anchor="w",
        ).pack(fill="x", padx=14, pady=(9, 3))
        body = tk.Frame(outer, bg=COLORS["card"], padx=14, pady=5)
        body.pack(fill="both", expand=True)
        outer._body = body
        return outer

    def _make_stat_tile(self, parent: tk.Frame, col: int, title: str, value: str, color: str) -> tk.Label:
        tile = tk.Frame(
            parent, bg=COLORS["card"], padx=14, pady=8,
            highlightbackground=COLORS["border"], highlightthickness=1,
        )
        tile.grid(
            row=0, column=col, sticky="ew",
            padx=(0 if col == 0 else 4, 0 if col == 3 else 4),
        )
        tk.Label(tile, text=title, font=(self.font_family, 8), fg=COLORS["muted"], bg=COLORS["card"]).pack(anchor="w")
        lbl = tk.Label(tile, text=value, font=(self.font_family, 12, "bold"), fg=color, bg=COLORS["card"])
        lbl.pack(anchor="w", pady=(2, 0))
        return lbl

    def _build_dashboard_tab(self, parent: tk.Frame) -> None:
        stats_row = tk.Frame(parent, bg=COLORS["bg"])
        stats_row.pack(fill="x", pady=(0, 8))
        for i in range(4):
            stats_row.columnconfigure(i, weight=1)

        self.stat_fixed = self._make_stat_tile(stats_row, 0, "แก้คำแล้วทั้งหมด", "0 คำ", COLORS["green"])
        self.stat_shield = self._make_stat_tile(stats_row, 1, "ป้องกันคำอาย (Shield)", "0 ครั้ง", COLORS["amber"])
        self.stat_mode = self._make_stat_tile(stats_row, 2, "โหมดหลัก", self._mode_label(self.config.mode), COLORS["accent"])
        self.stat_dict = self._make_stat_tile(stats_row, 3, "คลังคำในระบบ", "กำลังโหลด...", COLORS["text"])

        grid = tk.Frame(parent, bg=COLORS["bg"])
        grid.pack(fill="x", pady=(0, 8))
        grid.columnconfigure(0, weight=1)
        grid.columnconfigure(1, weight=1)

        card_mode = self._make_card(grid, "1. โหมดการทำงาน & Zero-Switch")
        card_mode.grid(row=0, column=0, sticky="nsew", padx=(0, 5))
        mb = card_mode._body
        modes = [
            ("zero_switch", "Zero-Switch (แนะนำ!): พิมพ์ได้เลยทั้ง TH/EN ไม่ต้องแตะปุ่มสลับ"),
            ("en_default", "EN เป็นหลัก: พลาดเป็นไทยแก้ให้ → จบประโยคกลับ EN"),
            ("th_default", "TH เป็นหลัก: พลาดเป็นอังกฤษแก้ให้ → จบประโยคกลับ TH"),
            ("manual", "Manual: แก้เฉพาะตอนกด Shift+Backspace / Shift+CapsLock"),
        ]
        for val, label in modes:
            tk.Radiobutton(
                mb, text=label, variable=self.var_mode, value=val,
                bg=COLORS["card"], fg=COLORS["text"], selectcolor=COLORS["card_alt"],
                activebackground=COLORS["card"], activeforeground=COLORS["accent"],
                font=(self.font_family, 9), anchor="w", command=self._apply_settings,
            ).pack(fill="x", pady=1)

        tk.Frame(mb, bg=COLORS["border"], height=1).pack(fill="x", pady=6)
        for var, label in [
            (self.var_midword, "แก้กลางคำทันทีเมื่อมั่นใจ (ลื่นไหลไม่สะดุด ไม่ต้องรอจบคำ)"),
            (self.var_retro, "ย้อนแก้คำสั้นก่อนหน้า (2–3 ตัว) เมื่อคำถัดไปยืนยันภาษา"),
            (self.var_win_mem, "จำภาษาแยกตามหน้าต่างแอป (Per-Window Memory)"),
            (self.var_shift_bs, "Shift+Backspace: Undo คำล่าสุด / กดซ้ำแก้ย้อนได้ 8 คำ"),
            (self.var_shift_caps, "Shift+CapsLock: แก้ข้อความที่ลากคลุมดำไว้"),
        ]:
            tk.Checkbutton(
                mb, text=label, variable=var,
                bg=COLORS["card"], fg=COLORS["text"], selectcolor=COLORS["card_alt"],
                activebackground=COLORS["card"], font=(self.font_family, 9),
                anchor="w", command=self._apply_settings,
            ).pack(fill="x", pady=1)

        card_guard = self._make_card(grid, "2. เกราะกันคำอาย • Smart Guards • ความไว")
        card_guard.grid(row=0, column=1, sticky="nsew", padx=(5, 0))
        gb = card_guard._body

        tk.Checkbutton(
            gb,
            text="🛡 Pre-Screen Shield: กักคำเสี่ยงไว้ใน RAM ไม่ให้ขึ้นจอ (super/select!)",
            variable=self.var_shield,
            bg=COLORS["card"], fg=COLORS["amber"], selectcolor=COLORS["card_alt"],
            activebackground=COLORS["card"], font=(self.font_family, 9, "bold"),
            anchor="w", command=self._apply_settings,
        ).pack(fill="x", pady=1)

        sh_row = tk.Frame(gb, bg=COLORS["card"])
        sh_row.pack(fill="x", pady=(1, 4))
        tk.Label(sh_row, text="เมื่อหยุด/Space ตรงคำที่กัก:", bg=COLORS["card"], fg=COLORS["muted"], font=(self.font_family, 8)).pack(side="left", padx=(20, 0))
        cb_sh = ttk.Combobox(sh_row, textvariable=self.var_shield_end, values=["convert_en", "flush_th"], state="readonly", width=12)
        cb_sh.pack(side="right")
        cb_sh.bind("<<ComboboxSelected>>", lambda _e: self._apply_settings())

        for var, label in [
            (self.var_code, "Code Guard: ข้าม camelCase, snake_case, URL, อีเมล, --flag"),
            (self.var_fullscreen, "Fullscreen Guard: พักอัตโนมัติขณะเล่นเกมเต็มจอ"),
            (self.var_barcode, "Barcode Guard: กันเครื่องสแกนบาร์โค้ด/คีย์รัว <22ms"),
            (self.var_ret_enter, "สลับกลับภาษาหลักเมื่อ Enter (เฉพาะโหมด EN/TH หลัก)"),
            (self.var_ret_idle, "สลับกลับภาษาหลักเมื่อหยุดพิมพ์ครบเวลา (EN/TH หลัก)"),
        ]:
            tk.Checkbutton(
                gb, text=label, variable=var,
                bg=COLORS["card"], fg=COLORS["text"], selectcolor=COLORS["card_alt"],
                activebackground=COLORS["card"], font=(self.font_family, 9),
                anchor="w", command=self._apply_settings,
            ).pack(fill="x", pady=1)

        osd_row = tk.Frame(gb, bg=COLORS["card"])
        osd_row.pack(fill="x", pady=(4, 2))
        tk.Label(osd_row, text="Mini OSD (ไม่แย่งโฟกัส):", bg=COLORS["card"], fg=COLORS["muted"], font=(self.font_family, 9)).pack(side="left")
        cb_osd = ttk.Combobox(osd_row, textvariable=self.var_osd, values=["caret", "bottom_right", "off"], state="readonly", width=13)
        cb_osd.pack(side="right")
        cb_osd.bind("<<ComboboxSelected>>", lambda _e: self._apply_settings())

        sliders = tk.Frame(gb, bg=COLORS["card"])
        sliders.pack(fill="x", pady=(1, 0))
        self._add_slider_row(sliders, "ความยาวขั้นต่ำ (ตัวอักษร):", self.var_min_chars, 2, 6, 1)
        self._add_slider_row(sliders, "หยุดพิมพ์ตรวจคำค้าง (ms):", self.var_word_idle, 300, 1400, 50)
        self._add_slider_row(sliders, "หยุดก่อนกลับภาษาหลัก (วิ):", self.var_ret_sec, 1.0, 10.0, 0.5)

        shortcut_bar = tk.Frame(parent, bg=COLORS["card_alt"], padx=14, pady=6)
        shortcut_bar.pack(fill="x", pady=(0, 8))
        tk.Label(
            shortcut_bar,
            text=f"ปุ่มลัด:   [{self.config.hotkey}] พัก/เปิดระบบ    •    [Shift + Backspace] Undo / แก้คำก่อนหน้าสูงสุด 8 คำ    •    [Shift + CapsLock] แก้ข้อความที่คลุมดำ",
            font=(self.font_family, 9, "bold"), fg=COLORS["accent"], bg=COLORS["card_alt"],
        ).pack(anchor="w")

        card_log = self._make_card(parent, "ประวัติการแก้คำ & Shield ล่าสุด (ปิดบังคำเสี่ยงอัตโนมัติ / เก็บใน RAM เท่านั้น)")
        card_log.pack(fill="both", expand=True)
        lb = card_log._body

        cols = ("time", "type", "dir", "from", "to", "app")
        self.tree_log = ttk.Treeview(lb, columns=cols, show="headings", height=6)
        for key, label, width in [
            ("time", "เวลา", 80),
            ("type", "ชนิด", 75),
            ("dir", "ทิศทาง", 100),
            ("from", "ข้อความเดิม", 190),
            ("to", "ผลลัพธ์", 190),
            ("app", "โปรแกรม / หมายเหตุ", 230),
        ]:
            self.tree_log.heading(key, text=label)
            self.tree_log.column(key, width=width, anchor="w" if key in ("from", "to", "app") else "center")
        scroll = ttk.Scrollbar(lb, orient="vertical", command=self.tree_log.yview)
        self.tree_log.configure(yscrollcommand=scroll.set)
        self.tree_log.pack(side="left", fill="both", expand=True)
        scroll.pack(side="right", fill="y")

    def _add_slider_row(self, parent: tk.Frame, label: str, var: tk.Variable, mn: float, mx: float, step: float) -> None:
        row = tk.Frame(parent, bg=COLORS["card"])
        row.pack(fill="x", pady=0)
        tk.Label(row, text=label, width=25, anchor="w", bg=COLORS["card"], fg=COLORS["muted"], font=(self.font_family, 8)).pack(side="left")
        tk.Scale(
            row, variable=var, from_=mn, to=mx, resolution=step,
            orient="horizontal", showvalue=True, length=140,
            bg=COLORS["card"], fg=COLORS["text"], troughcolor=COLORS["card_alt"],
            highlightthickness=0, activebackground=COLORS["accent"],
            font=(self.font_family, 8), command=lambda _v: self._apply_settings(),
        ).pack(side="right", fill="x", expand=True)

    def _build_simulator_tab(self, parent: tk.Frame) -> None:
        card_sim = self._make_card(parent, "จำลองการพิมพ์ทีละตัวอักษร + ทดสอบเกราะกันคำอาย (Pre-Screen Shield Simulator)")
        card_sim.pack(fill="x", pady=(0, 8))
        sb = card_sim._body

        row = tk.Frame(sb, bg=COLORS["card"])
        row.pack(fill="x", pady=2)
        tk.Label(row, text="สมมติแป้นเริ่มต้นเป็น:", bg=COLORS["card"], fg=COLORS["muted"], font=(self.font_family, 9)).pack(side="left")
        self.var_sim_lang = tk.StringVar(value="th")
        for val, text in [("th", "ไทย (TH) — เช่น ลืมสลับแล้วพิมพ์ super"), ("en", "อังกฤษ (EN)")]:
            tk.Radiobutton(
                row, text=text, variable=self.var_sim_lang, value=val,
                bg=COLORS["card"], fg=COLORS["text"], selectcolor=COLORS["card_alt"],
                activebackground=COLORS["card"], font=(self.font_family, 9, "bold"),
                command=self._run_simulation,
            ).pack(side="left", padx=8)

        self.var_sim_input = tk.StringVar(value="หียำพ หำสำแะ")
        self.var_sim_input.trace_add("write", lambda *_: self._run_simulation())
        tk.Entry(
            sb, textvariable=self.var_sim_input, font=(self.font_family, 13),
            bg=COLORS["card_alt"], fg=COLORS["text"], insertbackground=COLORS["accent"], relief="flat",
        ).pack(fill="x", pady=6, ipady=5)

        samples_frame = tk.Frame(sb, bg=COLORS["card"])
        samples_frame.pack(fill="x", pady=(2, 2))
        samples = [
            ("หียำพ", "th", "🛡 super (ติดแป้น TH)"),
            ("หำสำแะ", "th", "🛡 select (ติดแป้น TH)"),
            ("หียยนพะ", "th", "🛡 support (ติดแป้น TH)"),
            ("หำพอำพ", "th", "🛡 server (ติดแป้น TH)"),
            ("หีบ", "th", "✓ คำไทยจริง 'หีบ' (ต้องไม่สลับ)"),
            ("l;ylfu8iy[ gxHo8o", "en", "สวัสดีครับ เป็นคน"),
        ]
        for idx, (txt, lng, hint) in enumerate(samples):
            tk.Button(
                samples_frame, text=f"{hint}\n({txt})", font=(self.font_family, 8),
                bg=COLORS["card_alt"], fg=COLORS["text"], activebackground=COLORS["accent_dark"],
                relief="flat", padx=6, pady=4, cursor="hand2",
                command=lambda t=txt, l=lng: self._load_sim_sample(t, l),
            ).grid(row=idx // 3, column=idx % 3, padx=3, pady=3, sticky="ew")
        for c in range(3):
            samples_frame.columnconfigure(c, weight=1)

        card_out = self._make_card(parent, "ผลลัพธ์สุดท้าย & ไทม์ไลน์จังหวะที่ Shield / Zero-Switch ทำงาน")
        card_out.pack(fill="both", expand=True, pady=(0, 8))
        ob = card_out._body

        self.lbl_sim_out = tk.Label(
            ob, text="--", font=(self.font_family, 14, "bold"),
            fg=COLORS["green"], bg=COLORS["green_bg"], padx=14, pady=9, anchor="w",
        )
        self.lbl_sim_out.pack(fill="x", pady=(0, 6))

        self.txt_sim_events = tk.Text(
            ob, height=7, font=(self.font_family, 9),
            bg=COLORS["card_alt"], fg=COLORS["text"], relief="flat", padx=10, pady=8, wrap="word",
        )
        self.txt_sim_events.pack(fill="both", expand=True)

        card_bm = self._make_card(parent, "Built-in Accuracy & Zero-Flash Benchmark (49 กรณี)")
        card_bm.pack(fill="x")
        bb = card_bm._body
        top_bm = tk.Frame(bb, bg=COLORS["card"])
        top_bm.pack(fill="x")
        tk.Button(
            top_bm, text="รันชุดทดสอบความแม่นยำ 49 กรณี",
            font=(self.font_family, 9, "bold"), bg=COLORS["accent_dark"], fg="#FFFFFF",
            relief="flat", padx=14, pady=5, cursor="hand2", command=self._run_benchmark_ui,
        ).pack(side="left")
        self.lbl_bm_score = tk.Label(
            top_bm, text="ทดสอบทั้งคำปกติ, คำทับซ้อน, โค้ด และ Shield (super/select/support/server/หีบ)",
            font=(self.font_family, 9, "bold"), fg=COLORS["muted"], bg=COLORS["card"], padx=12,
        )
        self.lbl_bm_score.pack(side="left")

        self.txt_bm = tk.Text(
            bb, height=3, font=(self.font_family, 8),
            bg=COLORS["card_alt"], fg=COLORS["text"], relief="flat", padx=8, pady=5, wrap="word",
        )
        self.txt_bm.pack(fill="x", pady=(6, 0))

    def _build_dict_tab(self, parent: tk.Frame) -> None:
        top = tk.Frame(parent, bg=COLORS["bg"])
        top.pack(fill="x", pady=(0, 8))
        top.columnconfigure(0, weight=1)
        top.columnconfigure(1, weight=1)

        card_ext = self._make_card(top, "พจนานุกรมขนาดใหญ่ภายนอก & คำศัพท์ส่วนตัว")
        card_ext.grid(row=0, column=0, sticky="nsew", padx=(0, 5))
        eb = card_ext._body
        self.lbl_dict_detail = tk.Label(
            eb, text="--", font=(self.font_family, 9), fg=COLORS["text"], bg=COLORS["card"], justify="left", anchor="w",
        )
        self.lbl_dict_detail.pack(fill="x", pady=(0, 6))
        tk.Label(
            eb,
            text="วางไฟล์คำศัพท์ 1 คำต่อ 1 บรรทัด ในโฟลเดอร์นี้ได้ทันที:\n"
                 "• dict_th.txt  (แนะนำ: words_th.txt จาก PyThaiNLP 60,000+ คำ)\n"
                 "• dict_en.txt  (รายการคำศัพท์อังกฤษ 30,000+ คำ)\n"
                 "• user_th.txt / user_en.txt  (คำเฉพาะตัว/ชื่อเล่น/ศัพท์ในทีม)",
            font=(self.font_family, 8), fg=COLORS["muted"], bg=COLORS["card"], justify="left", anchor="w",
        ).pack(fill="x", pady=(0, 8))
        btns_ext = tk.Frame(eb, bg=COLORS["card"])
        btns_ext.pack(fill="x")
        tk.Button(
            btns_ext, text="เปิดโฟลเดอร์พจนานุกรม", font=(self.font_family, 9),
            bg=COLORS["card_alt"], fg=COLORS["accent"], relief="flat", padx=12, pady=5, cursor="hand2",
            command=self._open_data_dir,
        ).pack(side="left", padx=(0, 6))
        tk.Button(
            btns_ext, text="โหลดคลังคำใหม่ทันที", font=(self.font_family, 9, "bold"),
            bg=COLORS["accent_dark"], fg="#FFFFFF", relief="flat", padx=12, pady=5, cursor="hand2",
            command=self._reload_dict_ui,
        ).pack(side="left")

        card_sys = self._make_card(top, "วิธีสลับภาษา Windows & ปุ่มลัดระบบ")
        card_sys.grid(row=0, column=1, sticky="nsew", padx=(5, 0))
        syb = card_sys._body
        self._add_combo_row(syb, "วิธีหลักที่ใช้สลับภาษา:", self.var_switch_method, ["auto", "grave", "alt_shift", "win_space"])
        self._add_combo_row(syb, "วิธีสำรอง (สำหรับ LINE/Chrome):", self.var_fallback, ["grave", "alt_shift", "win_space", "none"])
        self._add_combo_row(syb, "ปุ่มลัดพัก/เปิดระบบ:", self.var_hotkey, ["F8", "F9", "F10", "Pause", "Ctrl+Alt+Space"])
        tk.Checkbutton(
            syb, text="ส่งเสียง Beep เบาๆ เมื่อสลับ/แก้คำ",
            variable=self.var_sound, bg=COLORS["card"], fg=COLORS["text"],
            selectcolor=COLORS["card_alt"], activebackground=COLORS["card"],
            font=(self.font_family, 9), anchor="w",
        ).pack(fill="x", pady=(6, 0))
        tk.Label(
            syb,
            text="Tip: หากเครื่องใช้ปุ่ม ~ เปลี่ยนภาษา ให้ตั้งวิธีสำรองเป็น 'grave'\nโปรแกรมจะสลับได้แม่นยำใน Chrome, LINE, Teams และ WinUI 3",
            font=(self.font_family, 8), fg=COLORS["muted"], bg=COLORS["card"], justify="left", anchor="w",
        ).pack(fill="x", pady=(6, 0))

        bottom = tk.Frame(parent, bg=COLORS["bg"])
        bottom.pack(fill="both", expand=True)
        bottom.columnconfigure(0, weight=2)
        bottom.columnconfigure(1, weight=3)
        bottom.columnconfigure(2, weight=2)

        card_shield = self._make_card(bottom, "🛡 กฎเกราะกันคำอาย (คำ=ตัวไทยถัดไปที่อนุญาต)")
        card_shield.grid(row=0, column=0, sticky="nsew", padx=(0, 5))
        self.txt_shield = tk.Text(
            card_shield._body, height=9, font=(self.font_family, 9),
            bg=COLORS["card_alt"], fg=COLORS["amber"], insertbackground=COLORS["amber"], relief="flat",
        )
        self.txt_shield.pack(fill="both", expand=True)
        self.txt_shield.insert("1.0", self.config.shield_rules_text)

        card_apps = self._make_card(bottom, "กฎเฉพาะแอป (Per-App Rules: exe=mode)")
        card_apps.grid(row=0, column=1, sticky="nsew", padx=5)
        self.txt_per_app = tk.Text(
            card_apps._body, height=9, font=(self.font_family, 9),
            bg=COLORS["card_alt"], fg=COLORS["text"], insertbackground=COLORS["accent"], relief="flat",
        )
        self.txt_per_app.pack(fill="both", expand=True)
        self.txt_per_app.insert("1.0", self.config.per_app_rules_text)

        card_wl = self._make_card(bottom, "คำยกเว้น Whitelist (ห้ามสลับ)")
        card_wl.grid(row=0, column=2, sticky="nsew", padx=(5, 0))
        self.txt_wl = tk.Text(
            card_wl._body, height=9, font=(self.font_family, 9),
            bg=COLORS["card_alt"], fg=COLORS["text"], insertbackground=COLORS["accent"], relief="flat", wrap="word",
        )
        self.txt_wl.pack(fill="both", expand=True)
        self.txt_wl.insert("1.0", self.config.whitelist_text)

        bar = tk.Frame(parent, bg=COLORS["bg"], pady=8)
        bar.pack(fill="x")
        tk.Button(
            bar, text="บันทึกกฎทั้งหมดและใช้งานทันที", font=(self.font_family, 10, "bold"),
            bg=COLORS["accent_dark"], fg="#FFFFFF", relief="flat", padx=20, pady=8, cursor="hand2",
            command=self._save_dict_tab,
        ).pack(side="right", padx=(8, 0))
        tk.Button(
            bar, text="ทดลองโชว์ Mini OSD", font=(self.font_family, 9),
            bg=COLORS["card"], fg=COLORS["green"], relief="flat", padx=14, pady=8, cursor="hand2",
            command=lambda: self.osd.show("🛡 แปลงคำเสี่ยง → super  [EN]", "green", self.config.osd_mode),
        ).pack(side="left")
        tk.Button(
            bar, text="คืนค่าโรงงาน", font=(self.font_family, 9),
            bg=COLORS["card"], fg=COLORS["muted"], relief="flat", padx=14, pady=8, cursor="hand2",
            command=self._reset_defaults,
        ).pack(side="right")

    def _add_combo_row(self, parent: tk.Frame, label: str, var: tk.StringVar, values: List[str]) -> None:
        row = tk.Frame(parent, bg=COLORS["card"])
        row.pack(fill="x", pady=3)
        tk.Label(row, text=label, width=25, anchor="w", bg=COLORS["card"], fg=COLORS["muted"], font=(self.font_family, 9)).pack(side="left")
        ttk.Combobox(row, textvariable=var, values=values, state="readonly", width=15).pack(side="right")

    def _build_toast_bar(self) -> None:
        footer = tk.Frame(self.root, bg=COLORS["card"])
        footer.pack(fill="x", side="bottom")
        self.lbl_toast = tk.Label(
            footer, text="", font=(self.font_family, 9),
            fg=COLORS["text"], bg=COLORS["card"], anchor="w", padx=18, pady=5,
        )
        self.lbl_toast.pack(side="left", fill="x", expand=True)
        tk.Label(
            footer,
            text=f"พัฒนาโดย {APP_AUTHOR}  •  {APP_ORG}",
            font=(self.font_family, 9),
            fg=COLORS["muted"], bg=COLORS["card"], anchor="e", padx=18, pady=5,
        ).pack(side="right")

    def show_toast(self, message: str, tone: str = "info") -> None:
        color = {"info": COLORS["accent"], "green": COLORS["green"], "amber": COLORS["amber"], "red": COLORS["red"]}.get(tone, COLORS["text"])
        self.lbl_toast.config(text=f"  {message}", fg=color)

    def _mode_label(self, mode: str) -> str:
        return {
            "zero_switch": "Zero-Switch",
            "en_default": "EN เป็นหลัก",
            "th_default": "TH เป็นหลัก",
            "manual": "Manual",
        }.get(mode, mode)

    def _refresh_dict_stats(self) -> None:
        th_tot, th_ext, en_tot, en_ext = self.detector.dict_stats()
        self.stat_dict.config(text=f"TH {th_tot:,} | EN {en_tot:,}")
        self.lbl_dict_detail.config(
            text=f"โฟลเดอร์: {DATA_DIR}\n"
                 f"คำไทยที่โหลดแล้ว: {th_tot:,} คำ (จากไฟล์ภายนอก +{th_ext:,})\n"
                 f"คำอังกฤษที่โหลดแล้ว: {en_tot:,} คำ (จากไฟล์ภายนอก +{en_ext:,})",
        )

    def _open_data_dir(self) -> None:
        ensure_data_dir()
        try:
            if IS_WINDOWS:
                os.startfile(str(DATA_DIR))
            elif sys.platform == "darwin":
                subprocess.Popen(["open", str(DATA_DIR)])
            else:
                subprocess.Popen(["xdg-open", str(DATA_DIR)])
        except Exception as exc:
            self.show_toast(f"เปิดโฟลเดอร์ไม่สำเร็จ: {exc}", "red")

    def _reload_dict_ui(self) -> None:
        self.detector.reload_dictionaries()
        self._refresh_dict_stats()
        self._run_simulation()
        self.show_toast("โหลดพจนานุกรมและกฎเกราะกันคำอายใหม่เรียบร้อยแล้ว", "green")

    def _on_toggle_btn(self) -> None:
        if not IS_WINDOWS:
            self.show_toast("Hook ทำงานเฉพาะบน Windows กรุณาทดลองในแท็บจำลองการพิมพ์ & Benchmark", "amber")
            return
        self.engine.toggle_enabled()

    def _update_toggle_ui(self, enabled: bool) -> None:
        if enabled:
            self.btn_toggle.config(text=f"● กำลังทำงาน ({self.config.hotkey})", bg=COLORS["green"])
            self.show_toast("เปิด Smart Lang Switcher แล้ว", "green")
        else:
            self.btn_toggle.config(text=f"○ พักชั่วคราว ({self.config.hotkey})", bg=COLORS["red"])
            self.show_toast("พักการทำงานชั่วคราวแล้ว", "amber")

    def _apply_settings(self) -> None:
        self.config.mode = self.var_mode.get()
        self.config.sensitive_shield = bool(self.var_shield.get())
        self.config.shield_action_on_end = self.var_shield_end.get()
        self.config.midword_autofix = bool(self.var_midword.get())
        self.config.retro_fix_prev = bool(self.var_retro.get())
        self.config.per_window_memory = bool(self.var_win_mem.get())
        self.config.pause_on_fullscreen = bool(self.var_fullscreen.get())
        self.config.barcode_guard = bool(self.var_barcode.get())
        self.config.code_guard = bool(self.var_code.get())
        self.config.osd_mode = self.var_osd.get()
        self.config.enable_shift_backspace = bool(self.var_shift_bs.get())
        self.config.enable_shift_capslock = bool(self.var_shift_caps.get())
        self.config.min_chars = int(self.var_min_chars.get())
        self.config.word_idle_ms = int(self.var_word_idle.get())
        self.config.return_on_enter = bool(self.var_ret_enter.get())
        self.config.return_on_space = bool(self.var_ret_space.get())
        self.config.return_on_idle = bool(self.var_ret_idle.get())
        self.config.return_idle_sec = float(self.var_ret_sec.get())
        self.config.return_only_if_auto = bool(self.var_ret_only_auto.get())
        self.config.save()
        self.stat_mode.config(text=self._mode_label(self.config.mode))
        self._run_simulation()

    def _save_dict_tab(self) -> None:
        self.config.switch_method = self.var_switch_method.get()
        self.config.fallback_shortcut = self.var_fallback.get()
        self.config.hotkey = self.var_hotkey.get()
        self.config.sound_feedback = bool(self.var_sound.get())
        self.config.shield_rules_text = self.txt_shield.get("1.0", "end").strip()
        self.config.per_app_rules_text = self.txt_per_app.get("1.0", "end").strip()
        self.config.whitelist_text = self.txt_wl.get("1.0", "end").strip()
        self.config.save()
        self.engine.reload_config()
        if IS_WINDOWS:
            self._update_toggle_ui(self.engine.enabled)
        self._refresh_dict_stats()
        self._run_simulation()
        self.show_toast("บันทึกกฎเกราะกันคำอาย, กฎเฉพาะแอป และ Whitelist เรียบร้อยแล้ว", "green")

    def _reset_defaults(self) -> None:
        fresh = AppConfig()
        self.config = fresh
        self.config.save()
        self.detector.config = fresh
        self.engine.config = fresh
        self.engine.reload_config()

        self.var_mode.set(fresh.mode)
        self.var_shield.set(fresh.sensitive_shield)
        self.var_shield_end.set(fresh.shield_action_on_end)
        self.var_midword.set(fresh.midword_autofix)
        self.var_retro.set(fresh.retro_fix_prev)
        self.var_win_mem.set(fresh.per_window_memory)
        self.var_fullscreen.set(fresh.pause_on_fullscreen)
        self.var_barcode.set(fresh.barcode_guard)
        self.var_code.set(fresh.code_guard)
        self.var_osd.set(fresh.osd_mode)
        self.var_shift_bs.set(fresh.enable_shift_backspace)
        self.var_shift_caps.set(fresh.enable_shift_capslock)
        self.var_min_chars.set(fresh.min_chars)
        self.var_word_idle.set(fresh.word_idle_ms)
        self.var_ret_enter.set(fresh.return_on_enter)
        self.var_ret_space.set(fresh.return_on_space)
        self.var_ret_idle.set(fresh.return_on_idle)
        self.var_ret_sec.set(fresh.return_idle_sec)
        self.var_ret_only_auto.set(fresh.return_only_if_auto)
        self.var_switch_method.set(fresh.switch_method)
        self.var_fallback.set(fresh.fallback_shortcut)
        self.var_hotkey.set(fresh.hotkey)
        self.var_sound.set(fresh.sound_feedback)

        self.txt_shield.delete("1.0", "end")
        self.txt_shield.insert("1.0", fresh.shield_rules_text)
        self.txt_per_app.delete("1.0", "end")
        self.txt_per_app.insert("1.0", fresh.per_app_rules_text)
        self.txt_wl.delete("1.0", "end")
        self.txt_wl.insert("1.0", fresh.whitelist_text)

        self.stat_mode.config(text=self._mode_label(fresh.mode))
        self._refresh_dict_stats()
        self._run_simulation()
        self.show_toast("คืนค่าเริ่มต้นเรียบร้อยแล้ว", "info")

    def _load_sim_sample(self, text: str, start_lang: str) -> None:
        self.var_sim_lang.set(start_lang)
        self.var_sim_input.set(text)
        self._run_simulation()

    def _run_simulation(self) -> None:
        raw = self.var_sim_input.get()
        start_lang = self.var_sim_lang.get()
        final_text, end_lang, events, leaked = self.detector.simulate_zero_switch(raw, start_lang)
        badge = "  ⚠ พบคำเสี่ยงหลุดจอ!" if leaked else "  🛡 ปลอดภัย: คำเสี่ยงไม่เคยขึ้นจอ"
        fg = COLORS["red"] if leaked else COLORS["green"]
        self.lbl_sim_out.config(text=f"ผลลัพธ์:  {final_text}    (จบที่แป้น {end_lang.upper()}){badge}", fg=fg)
        self.txt_sim_events.config(state="normal")
        self.txt_sim_events.delete("1.0", "end")
        for ev in events:
            self.txt_sim_events.insert("end", f"• {ev}\n")
        self.txt_sim_events.config(state="disabled")

    def _run_benchmark_ui(self) -> None:
        passed, total, fails = self.detector.run_benchmark()
        pct = (passed / total) * 100 if total else 0.0
        color = COLORS["green"] if passed == total else COLORS["amber"]
        self.lbl_bm_score.config(text=f"ผ่าน {passed}/{total} กรณี ({pct:.1f}%)", fg=color)
        self.txt_bm.config(state="normal")
        self.txt_bm.delete("1.0", "end")
        if not fails:
            self.txt_bm.insert("end", "✓ ผ่านครบทุกกรณี! ทั้ง Zero-Flash Shield (super/select/support/server/submit/หีบ), คำทับซ้อน และ Code Guard")
        else:
            for line in fails:
                self.txt_bm.insert("end", line + "\n")
        self.txt_bm.config(state="disabled")

    def _poll_updates(self) -> None:
        while True:
            try:
                evt = self.ui_queue.get_nowait()
            except queue.Empty:
                break

            kind = evt[0]
            if kind == "osd":
                self.osd.show(evt[1], evt[2], self.config.osd_mode)
            elif kind == "fixed":
                info = evt[1]
                if info["type"] == "SHIELD":
                    self.shield_count += 1
                    self.stat_shield.config(text=f"{self.shield_count} ครั้ง")
                elif info["type"] != "UNDO":
                    self.fix_count += 1
                    self.stat_fixed.config(text=f"{self.fix_count} คำ")
                self.tree_log.insert(
                    "", 0,
                    values=(info["time"], info["type"], info["dir"], info["from_text"], info["to_text"], info["app"]),
                )
                children = self.tree_log.get_children()
                if len(children) > 120:
                    self.tree_log.delete(children[-1])
                tone = "green" if info["type"] in ("AUTO", "SHIELD") else "amber"
                self.show_toast(f"[{info['type']} {info['dir']}] {info['from_text']} → {info['to_text']}", tone)
            elif kind == "returned_default":
                self.show_toast(f"สลับกลับภาษาหลัก [{evt[1].upper()}] แล้ว", "info")
            elif kind == "status_toggle":
                self._update_toggle_ui(evt[1])
            elif kind == "error":
                self.show_toast(evt[1], "red")

        if IS_WINDOWS:
            try:
                _, _, live_lang, exe_name = get_foreground_info()
                eff = self.engine.effective_mode(exe_name)
                label = {"en": "EN", "th": "TH"}.get(live_lang, "--")
                self.lbl_curr_lang.config(
                    text=f"LAYOUT: {label} ({self._mode_label(eff)})",
                    fg=COLORS["accent"] if live_lang == "en" else (COLORS["green"] if live_lang == "th" else COLORS["muted"]),
                )
                caps = bool(user32.GetKeyState(VK_CAPITAL) & 1)
                if caps:
                    self.lbl_caps.pack(side="left", padx=3)
                else:
                    self.lbl_caps.pack_forget()
            except Exception:
                pass

        self.root.after(110, self._poll_updates)

    def _on_close(self) -> None:
        self.engine.stop()
        self.root.destroy()

    def run(self) -> None:
        self.root.mainloop()


if __name__ == "__main__":
    app = SmartLangSwitcherApp()
    app.run()