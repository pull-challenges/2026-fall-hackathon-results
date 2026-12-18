#include <stdio.h>
#include <stdlib.h>

int main() {
    srand(42);
    printf("First 100 rand() calls with seed 42:\n");
    for (int i = 0; i < 100; i++) {
        printf("%d\n", rand());
    }
    return 0;
}
