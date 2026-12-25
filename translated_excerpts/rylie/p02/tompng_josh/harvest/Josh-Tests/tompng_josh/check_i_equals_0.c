#include <stdio.h>

#define P 13

int main() {
    printf("=== Critical question: What reads from what in i=0? ===\n\n");
    
    printf("C code line: for(int*p=V,l,h,i=0,j,k,m,n;...;i++,b=J+l,p=W+l)\n");
    printf("             for(k=P,l=i*k;k--;){...}\n\n");
    
    printf("On i=0:\n");
    printf("1. p initialized to V\n");
    printf("2. b initialized to I\n");
    printf("3. l is NOT yet set (uninitialized variable!)\n");
    printf("4. Inner loop: k=P, l=0*P=0\n");
    printf("5. Loop body reads from:\n");
    printf("   - p[k] where p points to V  -> reads V[k]\n");
    printf("   - b[k][m] where b points to I -> reads I[k][m]\n");
    printf("   - p[h] -> reads V[h]\n");
    printf("   - b[h][n] -> reads I[h][n]\n\n");
    
    printf("After i=0 inner loop, increment executes: b=J+l, p=W+l\n");
    printf("At this point l=0 (from the last inner iteration)\n");
    printf("So b=J+0, p=W+0\n\n");
    
    printf("On i=1:\n");
    printf("1. Enter outer loop\n");
    printf("2. p currently points to W+0\n");
    printf("3. b currently points to J+0\n");
    printf("4. Inner loop: k=P, l=1*P=13\n");
    printf("5. Loop body reads from:\n");
    printf("   - p[k] where p points to W+0  -> reads (W+0)[k] = W[0+k]\n");
    printf("   - b[k][m] where b points to J+0 -> reads (J+0)[k][m] = J[0+k][m]\n");
    printf("   - p[h] -> reads W[0+h]\n");
    printf("   - b[h][n] -> reads J[0+h][n]\n\n");
    
    printf("So:\n");
    printf("i=0: reads V and I arrays\n");
    printf("i=1: reads W[0..12] and J[0..12] (what was written in i=0)\n");
    printf("i=2: reads W[13..25] and J[13..25] (what was written in i=1)\n\n");
    
    printf("Your Rust code:\n");
    printf("let read_l = if i == 0 { 0 } else { (i-1)*P };\n");
    printf("vk = if i == 0 { V[k] } else { W[read_l + k] };\n\n");
    
    printf("This seems correct!\n");
    
    return 0;
}
