#include "core.h"
#include <stdio.h>

int main(void) {
    int* list_of_ten_integers = b3Alloc(sizeof(int) * 10);
    printf("(list of 10) pointer at: %p\n", list_of_ten_integers);
    int* list_of_5_integers = b3Alloc(sizeof(int) * 5);
    int* list_of_5_integers_prime = b3Alloc(sizeof(int) * 5);
    printf("(list of 5) pointer at: %p\n", list_of_5_integers);
    printf("(list of 5') pointer at: %p\n", list_of_5_integers_prime);
    printf("Delta (5 - 10): %td bytes\n",(char*)list_of_5_integers - (char*)list_of_ten_integers);
    printf("Delta (5' - 5): %td bytes\n",(char*)list_of_5_integers_prime - (char*)list_of_5_integers);
    b3Free(list_of_ten_integers, sizeof(int) * 10);
    int* list_of_5_integers_first = b3Alloc(sizeof(int) * 5);
    printf("(list of new 5) pointer at: %p\n", list_of_5_integers_first);
    printf("Delta (new 5 - old 5): %td bytes\n",(char*)list_of_5_integers_first - (char*)list_of_5_integers);
    printf("Delta (new 5 - old 5'): %td bytes\n",(char*)list_of_5_integers_first - (char*)list_of_5_integers_prime);
    b3Free(list_of_5_integers, sizeof(int) * 5);
    b3Free(list_of_5_integers_prime, sizeof(int) * 5);
    b3Free(list_of_5_integers_first, sizeof(int) * 5);

    return 0;
}
