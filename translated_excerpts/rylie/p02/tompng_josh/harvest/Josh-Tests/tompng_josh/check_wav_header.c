#include <stdio.h>
#include <stdlib.h>

int main(int argc, char *argv[]) {
    FILE *f = fopen(argv[1], "rb");
    
    // Read header
    char riff[4], chunksize[4], wave[4];
    fread(riff, 1, 4, f);
    fread(chunksize, 1, 4, f);
    fread(wave, 1, 4, f);
    
    printf("Header: %.4s %.4s\n", riff, wave);
    
    // Read until we find 'data' chunk
    char chunk_id[4];
    unsigned int chunk_size;
    
    while (fread(chunk_id, 1, 4, f) == 4) {
        fread(&chunk_size, 4, 1, f);
        printf("Chunk: %.4s size=%u at offset %ld\n", chunk_id, chunk_size, ftell(f) - 8);
        
        if (chunk_id[0] == 'd' && chunk_id[1] == 'a' && chunk_id[2] == 't' && chunk_id[3] == 'a') {
            printf("Audio data starts at offset %ld\n", ftell(f));
            break;
        }
        fseek(f, chunk_size, SEEK_CUR);
    }
    
    fclose(f);
    return 0;
}
