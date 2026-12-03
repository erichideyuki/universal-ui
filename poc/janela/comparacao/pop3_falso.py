#!/usr/bin/env python3
"""Servidor POP3 falso para a comparação com clientes de email da época.

Entrega as mesmas mensagens da POC (`src/mail.rs`): 8 conversas, 11 mensagens, texto puro em ISO-8859-1. Aceita
qualquer usuário e senha, nunca apaga nada, e escreve cada comando com a hora, para dar para ver quando o cliente
buscou o quê. Há também um SMTP que aceita e joga fora, porque os clientes pedem um servidor de saída.

    python3 pop3_falso.py [porta_pop3] [porta_smtp]      (padrão 1110 e 2525)
"""
import socketserver
import sys
import threading
import time

EU = "Eric <eu@casa.example>"
# (assunto, [(de, endereço, minutos atrás, corpo)])
CONVERSAS = [
    ("Feijoada de sábado", [
        ("Dona Marta", "marta", 10, "Tudo bem por aí? Ontem passei naquele restaurante de que você gosta e pedi a feijoada completa. Comendo, lembrei de você. Sábado eu faço uma aqui em casa: traga a farinha e a fome."),
    ]),
    ("Clube do jantar", [
        ("Sofia Duarte", "sofia", 20, "Acho que chegou a hora de a gente experimentar aquela casa de massas nova do centro, a que não tem cardápio. Alguém tem outra sugestão para o clube do jantar desta semana? Estou muito curiosa com a ideia de um restaurante em que ninguém escolhe o próprio prato: pode ser divertido, pode ser um desastre, pode ser os dois :)\n\nSofia"),
        ("Eric", "eu", 4, "Boa! Eu tinha esquecido desse lugar. Topo arriscar nesta semana e deixar o controle na mão da cozinha. Se der errado, a sobremesa é por minha conta.\n\nAlguém consegue reservar para as oito? Somos cinco, seis se o Zeca levar a irmã."),
        ("Lia Macedo", "lia", 2, "Reservo eu. Mesa para seis, às oito, em nome do clube."),
    ]),
    ("Este programa de culinária é a sua cara", [
        ("Lia Macedo", "lia", 120, "Você ia adorar o programa de culinária que comecei a ver. Quem produz é um baterista que largou a banda para cozinhar, e cada episódio é numa cozinha de rua diferente. O terceiro é todo sobre caldos, e eu pensei em você do começo ao fim."),
    ]),
    ("Orçamento do conserto", [
        ("Oficina do Raul", "oficina", 180, "Bom dia. Segue o orçamento do conserto: troca das pastilhas, alinhamento e uma lâmpada da lanterna traseira. Fica pronto na quinta, até o meio-dia. Se quiser que eu veja também o barulho na porta, me avise até amanhã."),
    ]),
    ("Fotos da trilha", [
        ("Bia Nogueira", "bia", 1500, "Subi as fotos da trilha para a pasta de sempre. As do mirante ficaram ótimas, apesar da neblina. A do Tom escorregando na lama é a melhor de todas, e ele já pediu para ninguém publicar, então é claro que vai para o grupo."),
        ("Tom Reis", "tom", 1440, "Eu vi essa ameaça. Lembrem que eu também tenho fotos de vocês na subida."),
    ]),
    ("Reunião de condomínio", [
        ("Síndico", "sindico", 1600, "Prezados, a reunião de condomínio fica para a terça que vem, às 19h30, no salão. Na pauta: a pintura da fachada, o portão da garagem e o horário da obra do 302. Quem não puder ir pode mandar o voto por escrito."),
    ]),
    ("Sua assinatura vence em 5 dias", [
        ("Jornal da Cidade", "jornal", 2900, "Olá! Sua assinatura vence em 5 dias. Para continuar recebendo a edição de domingo em casa e o acesso completo ao site, renove até sexta. Quem renova por um ano ganha dois meses."),
    ]),
    ("Receita do pão", [
        ("Vó Nena", "nena", 4300, "Meu filho, a receita do pão é esta: um quilo de farinha, dois ovos, um copo de leite morno, uma colher de fermento, sal e paciência. Sova bem e deixa crescer até dobrar. Não abre o forno antes da hora, que ele murcha."),
    ]),
]


def q(texto):
    """Cabeçalho com acentos, no formato da RFC 2047."""
    if texto.isascii():
        return texto
    return "=?iso-8859-1?Q?" + "".join(c if c.isascii() and c.isalnum() else "_" if c == " " else "=%02X" % ord(c.encode("latin-1")) for c in texto) + "?="


def mensagens(agora):
    saida = []
    for assunto, lista in CONVERSAS:
        for i, (nome, conta, minutos, corpo) in enumerate(lista):
            quando = time.strftime("%a, %d %b %Y %H:%M:%S -0300", time.localtime(agora - minutos * 60))
            linhas = [
                "From: %s <%s@casa.example>" % (q(nome), conta),
                "To: " + EU,
                "Subject: " + q(("Re: " if i else "") + assunto),
                "Date: " + quando,
                "Message-ID: <%s-%d@casa.example>" % (conta, minutos),
                "MIME-Version: 1.0",
                "Content-Type: text/plain; charset=iso-8859-1",
                "Content-Transfer-Encoding: 8bit",
                "",
            ]
            # quebra em 72 colunas, como um cliente da época mandaria
            for paragrafo in corpo.split("\n"):
                linha = ""
                for palavra in paragrafo.split(" "):
                    if linha and len(linha) + 1 + len(palavra) > 72:
                        linhas.append(linha)
                        linha = palavra
                    else:
                        linha = (linha + " " + palavra) if linha else palavra
                linhas.append(linha)
            saida.append(("\r\n".join(linhas) + "\r\n").encode("latin-1"))
    # do mais antigo para o mais novo, como chegaria numa caixa de verdade
    return saida[::-1]


INICIO = time.time()
CAIXA = mensagens(INICIO)
trava = threading.Lock()


def nota(quem, texto):
    with trava:
        print("%8.3f %s %s" % (time.time() - INICIO, quem, texto), flush=True)


class Pop3(socketserver.StreamRequestHandler):
    def manda(self, texto):
        self.wfile.write(texto.encode("latin-1") + b"\r\n")

    def handle(self):
        nota("pop3", "conexão de %s" % (self.client_address,))
        self.manda("+OK servidor falso da POC")
        while True:
            linha = self.rfile.readline()
            if not linha:
                break
            partes = linha.decode("latin-1").strip().split()
            if not partes:
                continue
            comando, args = partes[0].upper(), partes[1:]
            nota("pop3", " ".join([comando] + (["***"] if comando == "PASS" else args)))
            n = int(args[0]) - 1 if args and args[0].isdigit() else -1
            if comando in ("USER", "PASS", "NOOP", "RSET", "DELE"):
                self.manda("+OK")
            elif comando == "STAT":
                self.manda("+OK %d %d" % (len(CAIXA), sum(map(len, CAIXA))))
            elif comando in ("LIST", "UIDL"):
                item = (lambda i: "%d %d" % (i + 1, len(CAIXA[i]))) if comando == "LIST" else (lambda i: "%d poc%02d" % (i + 1, i + 1))
                if 0 <= n < len(CAIXA):
                    self.manda("+OK " + item(n))
                else:
                    self.manda("+OK")
                    for i in range(len(CAIXA)):
                        self.manda(item(i))
                    self.manda(".")
            elif comando in ("RETR", "TOP") and 0 <= n < len(CAIXA):
                dados = CAIXA[n]
                if comando == "TOP":
                    cabecalho, _, corpo = dados.partition(b"\r\n\r\n")
                    quantas = int(args[1]) if len(args) > 1 else 0
                    dados = cabecalho + b"\r\n\r\n" + b"\r\n".join(corpo.split(b"\r\n")[:quantas]) + b"\r\n"
                self.manda("+OK %d octets" % len(dados))
                for l in dados.split(b"\r\n")[:-1]:
                    self.wfile.write((b"." + l if l.startswith(b".") else l) + b"\r\n")
                self.manda(".")
            elif comando == "QUIT":
                self.manda("+OK até logo")
                break
            elif comando == "CAPA":
                self.manda("+OK")
                for c in ("USER", "UIDL", "TOP", "."):
                    self.manda(c)
            else:
                self.manda("-ERR não sei")
        nota("pop3", "fim")


class Smtp(socketserver.StreamRequestHandler):
    def handle(self):
        nota("smtp", "conexão")
        self.wfile.write(b"220 servidor falso\r\n")
        dados = False
        while True:
            linha = self.rfile.readline()
            if not linha:
                break
            texto = linha.decode("latin-1").strip()
            if dados:
                if texto == ".":
                    dados = False
                    self.wfile.write(b"250 jogado fora\r\n")
                continue
            comando = texto.split(" ")[0].upper()
            nota("smtp", texto)
            if comando == "DATA":
                dados = True
                self.wfile.write(b"354 pode mandar\r\n")
            elif comando == "QUIT":
                self.wfile.write(b"221 tchau\r\n")
                break
            else:
                self.wfile.write(b"250 ok\r\n")


class Servidor(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


if __name__ == "__main__":
    pop, smtp = (int(sys.argv[1]) if len(sys.argv) > 1 else 1110), (int(sys.argv[2]) if len(sys.argv) > 2 else 2525)
    threading.Thread(target=Servidor(("0.0.0.0", smtp), Smtp).serve_forever, daemon=True).start()
    nota("----", "%d mensagens; POP3 na porta %d, SMTP na %d" % (len(CAIXA), pop, smtp))
    Servidor(("0.0.0.0", pop), Pop3).serve_forever()
