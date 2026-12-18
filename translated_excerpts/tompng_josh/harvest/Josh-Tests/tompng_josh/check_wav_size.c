#include <stdio.h>
#include <stdint.h>

int main(int argc, char *argv[]) {
    FILE *f = fopen(argv[1], "rb");
    uint32_t riff_size;
    fseek(f, 4, SEEK_SET);
    fread(&riff_size, 4, 1, f);
    printf("%s RIFF size: %u bytes, data size: %u, samples: %u\n", 
           argv[1], riff_size + 8, riff_size - 32, (riff_size - 32) / 4);
    fclose(f);
    return 0;
}
