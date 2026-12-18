#include <stdio.h>
#include <stdlib.h>

int main() {
    srand(1234);
    printf("First 20 rand() values:\n");
    for(int i = 0; i < 20; i++) {
        printf("%d\n", rand());
    }
    return 0;
}
