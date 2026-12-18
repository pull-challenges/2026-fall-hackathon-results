#include <stdio.h>
#include <stdlib.h>

int main(int argc, char *argv[]) {
    int X = (argc > 1) ? atoi(argv[1]) : 10;
    X = X * 44100;
    
    int H = 44100;
    int a_period = H * 60;
    int a = H / 4;
    
    printf("Music block execution pattern for X=%d samples:\n", X);
    
    int exec_count = 0;
    for (int i = 0; i < X; i++) {
        int c = (i - H * 10) % a_period;
        if (c >= 0 && (c % a) == 0 && c <= (H * 40)) {
            printf("  i=%d: c=%d, condition=TRUE\n", i, c);
            exec_count++;
            if (exec_count >= 10) {  // Just print first 10
                printf("  ...\n");
                break;
            }
        }
    }
    
    return 0;
}
