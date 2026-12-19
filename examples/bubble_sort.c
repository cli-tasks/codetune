/* Bubble sort con corte temprano.
 * Solo se lee como texto: codetune nunca compila ni ejecuta este archivo.
 */

#include <stddef.h>

void bubble_sort(int *values, size_t length) {
    for (size_t end = length; end > 1; --end) {
        int swapped = 0;
        for (size_t i = 1; i < end; ++i) {
            if (values[i - 1] > values[i]) {
                int tmp = values[i - 1];
                values[i - 1] = values[i];
                values[i] = tmp;
                swapped = 1;
            }
        }
        if (!swapped) {
            break;
        }
    }
}
