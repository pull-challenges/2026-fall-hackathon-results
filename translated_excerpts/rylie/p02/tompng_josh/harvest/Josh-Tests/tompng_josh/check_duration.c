#include <stdio.h>
#include <stdint.h>

int main(int argc, char *argv[]) {
    for (int i = 1; i < argc; i++) {
        FILE *f = fopen(argv[i], "rb");
        if (!f) continue;
        uint32_t riff_size;
        fseek(f, 4, SEEK_SET);
        fread(&riff_size, 4, 1, f);
        int samples = (riff_size - 32) / 4;
        int seconds = samples / 44100;
        printf("%s: %d samples = %.1f seconds\n", argv[i], samples, samples / 44100.0);
        fclose(f);
    }
    return 0;
}
