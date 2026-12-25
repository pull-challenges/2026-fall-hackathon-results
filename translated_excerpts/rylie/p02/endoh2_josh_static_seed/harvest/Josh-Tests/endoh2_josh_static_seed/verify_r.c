#include <stdio.h>
int main() {
    int R = 4128;
    printf("Initial R = %d\n", R);
    
    R = 65535 & (R * 3533 + 1);
    printf("After first calc: R = %d\n", R);
    
    // Let's verify the bitwise AND
    int val = 4128 * 3533 + 1;
    printf("4128 * 3533 + 1 = %d\n", val);
    printf("65535 in binary = 0x%04x\n", 65535);
    printf("%d in binary = 0x%x\n", val, val);
    printf("AND result = %d (0x%x)\n", 65535 & val, 65535 & val);
    
    return 0;
}
