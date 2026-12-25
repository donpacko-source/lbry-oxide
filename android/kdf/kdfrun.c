/* Kleines Startprogramm für das Komodo DeFi Framework (KDF, GPL-3.0) auf Android.
 * Das Projekt liefert für Android nur eine Bibliothek (libkdf.a), kein fertiges Programm. Dieses Stück macht daraus ein eigenes Programm,
 * das der Node wie auf dem PC als getrennten Prozess startet und beendet. Einstellungen kommen aus MM_CONF_PATH, die Coins aus MM_COINS_PATH.
 * Dieses Startprogramm steht zusammen mit KDF unter GPL-3.0. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

extern int8_t mm2_main(const char *conf, void (*log_cb)(const char *line));
extern int8_t mm2_main_status(void);

static void on_log(const char *line) {
    fputs(line, stdout);
    fputc('\n', stdout);
    fflush(stdout);
}

static char *slurp(const char *path, size_t *len) {
    FILE *f = path ? fopen(path, "rb") : NULL;
    if (!f) return NULL;
    fseek(f, 0, SEEK_END);
    long n = ftell(f);
    rewind(f);
    char *b = n >= 0 ? malloc((size_t)n + 1) : NULL;
    if (b) {
        *len = fread(b, 1, (size_t)n, f);
        b[*len] = 0;
    }
    fclose(f);
    return b;
}

int main(void) {
    size_t cn = 0, kn = 0;
    const pid_t parent = getppid();
    char *conf = slurp(getenv("MM_CONF_PATH"), &cn), *coins = slurp(getenv("MM_COINS_PATH"), &kn);
    if (!conf || !coins) {
        fputs("kdfrun: Einstellungen oder Coin-Liste fehlen\n", stderr);
        return 2;
    }
    while (cn && conf[cn - 1] != '}') cn--;
    if (!cn) return 2;
    conf[cn - 1] = 0;
    char *all = malloc(cn + kn + 16);
    if (!all) return 2;
    sprintf(all, "%s,\"coins\":%s}", conf, coins);
    memset(conf, 0, cn);
    int rc = mm2_main(all, on_log);
    if (rc) {
        fprintf(stderr, "kdfrun: mm2_main meldet %d\n", rc);
        return 3;
    }
    int seen = 0, last = -1;
    for (int t = 0;; t++) {
        sleep(1);
        if (getppid() != parent) return 5; /* Die App ist beendet, dann endet auch KDF */
        int st = mm2_main_status();
        if (st != last) {
            printf("kdfrun: Zustand %d\n", st);
            fflush(stdout);
            last = st;
        }
        if (st > 0) seen = 1;
        if (st == 0 && (seen || t > 60)) return 4;
    }
}
