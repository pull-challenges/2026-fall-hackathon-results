#include <stdlib.h>
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv) {
    int X = 0, a = 0;
    char *B;
    int H = 44100;
    
    for (char **A = argv + 1; *A; a = a && !*B ? X ? (printf("SEED: %d\n", a), 0) : (printf("DURATION: X = %d samples\n", X = a * H), X = a * H) : (printf("FILENAME: %s\n", *A), 0)) {
        a = strtol(*A, &B, 0);
        printf("  parsed %s -> a=%d, B=%p (*B=%d)\n", *A, a, (void*)B, *B);
        A++;
    }
    
    X = X ? X : H * 300;
    printf("Final X = %d samples (%.1f seconds)\n", X, X / 44100.0);
    return 0;
}
