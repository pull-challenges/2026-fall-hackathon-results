#include <stdio.h>

// C code flow:
// if(b)
//     O[0]+=x*R;
// else if((O[a]+=x*R,c=d%3)&&(c=o-7-6*c)>=0)
//     O[n[c]]+=x*R;

// Key insight: This is NOT a simple if/else
// Let me trace through:
// 1. if b is true: O[0] += x*R  (1 random call: R)
// 2. if b is false: 
//    a. evaluate condition: (O[a]+=x*R,c=d%3)
//       - This UNCONDITIONALLY does: O[a]+=x*R  (1 random call: R)
//       - Then returns: c=d%3
//    b. if that c is non-zero AND (c=o-7-6*c)>=0:
//       - Do: O[n[c]]+=x*R  (1 random call: R)

// So total random calls:
// - if b: 1 call
// - else if b is false:
//   - always: 1 call for O[a]+=x*R
//   - conditionally: 1 call for O[n[c]]+=x*R

int main() {
    printf("C code structure:\n\n");
    printf("if(b_check)\n");
    printf("    O[0] += random()  // 1 random call\n\n");
    printf("else if((O[a] += random(), c=d%%3) && (c=o-7-6*c)>=0)\n");
    printf("    O[n[c]] += random()  // 1 more random call\n\n");
    printf("// And note: O[a]+=random() ALWAYS executes in the else branch,\n");
    printf("// even if the full condition is false!\n");
    
    return 0;
}
