#!/usr/bin/env python3
"""Faz um disquete de 1,44 MB (FAT12) com os arquivos dados na raiz:  fd.py saida.img arquivo [arquivo ...]"""
import os
import struct
import sys

saida, arquivos = sys.argv[1], sys.argv[2:]
SETOR, TOTAL, FAT_SETORES, RAIZ = 512, 2880, 9, 224
bs = bytearray(SETOR)
bs[0:3] = b"\xeb\x3c\x90"
bs[3:11] = b"MSDOS5.0"
struct.pack_into("<HBHBHHBHHHIIBBBI", bs, 11, SETOR, 1, 1, 2, RAIZ, TOTAL, 0xF0, FAT_SETORES, 18, 2, 0, 0, 0, 0, 0x29, 0x12345678)
bs[43:54] = b"UUI        "
bs[54:62] = b"FAT12   "
bs[510:512] = b"\x55\xaa"
fat = [0xFF0, 0xFFF]
raiz = bytearray(RAIZ * 32)
dados = bytearray()
for n, caminho in enumerate(arquivos):
    conteudo = open(caminho, "rb").read()
    nome, ext = os.path.splitext(os.path.basename(caminho).upper())
    primeiro = len(fat)
    setores = max(1, -(-len(conteudo) // SETOR))
    for i in range(setores):
        fat.append(primeiro + i + 1 if i + 1 < setores else 0xFFF)
    dados += conteudo + bytes(setores * SETOR - len(conteudo))
    struct.pack_into("<8s3sB10xHHHI", raiz, n * 32, nome[:8].ljust(8).encode(), ext[1:4].ljust(3).encode(), 0x20, 0, 0x21, primeiro, len(conteudo))
tabela = bytearray(FAT_SETORES * SETOR)
for i in range(0, len(fat), 2):
    a = fat[i]
    b = fat[i + 1] if i + 1 < len(fat) else 0
    tabela[i // 2 * 3:i // 2 * 3 + 3] = bytes([a & 0xFF, (a >> 8) | ((b & 0xF) << 4), b >> 4])
img = bytes(bs) + bytes(tabela) * 2 + bytes(raiz) + bytes(dados)
img += bytes(TOTAL * SETOR - len(img))
open(saida, "wb").write(img)
print(saida, len(img), "bytes;", len(arquivos), "arquivo(s)")
