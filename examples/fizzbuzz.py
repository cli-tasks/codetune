"""FizzBuzz clásico, legible y determinista.

Solo se lee como texto: codetune nunca ejecuta este archivo.
"""


def fizzbuzz(limit: int) -> list[str]:
    result = []
    for number in range(1, limit + 1):
        if number % 15 == 0:
            result.append("FizzBuzz")
        elif number % 3 == 0:
            result.append("Fizz")
        elif number % 5 == 0:
            result.append("Buzz")
        else:
            result.append(str(number))
    return result


if __name__ == "__main__":
    print("\n".join(fizzbuzz(100)))
