<?php
// class_implements of PHP's throwables and of the page's classes: a class that names no
// interface and declares no __toString of its own lists its parent's the other way round.
interface I {} interface J {} interface K extends J {} interface L extends K, I {} interface M extends L {}
class P implements I, J {}
class Q extends P {}
class R extends Q {}
class Q2 extends P implements K {}
class Q4 extends P implements I {}
class P3 implements K, I {}
class Q3 extends P3 {}
class R3 extends Q3 {}
class E extends Exception {}
class E2 extends E {}
class E3 extends E2 {}
class Ei extends Exception implements I {}
class Ei2 extends Ei {}
class Es extends Exception { function __toString(): string { return ''; } }
class Ec extends Exception implements Countable { function count(): int { return 0; } }
class Ec2 extends Ec {}
class Er extends RuntimeException {}
class Er2 extends Er {}
class Ea extends ArgumentCountError {}
class Eb extends InvalidArgumentException {}
class Ee extends ErrorException {}
class G extends Error {}
class G2 extends G {}
class S { function __toString(): string { return ''; } }
class S2 extends S {}
class Si implements I { function __toString(): string { return ''; } }
class Si2 extends Si {}
interface IS extends Stringable {}
class Ss implements IS { function __toString(): string { return ''; } }
class Ss2 extends Ss {}
trait Tr { function __toString(): string { return ''; } }
class Pt extends P { use Tr; }
class Pt2 extends Pt {}
class Et extends Exception { use Tr; }
class Pl implements L {}
class Pl2 extends Pl {}
class Pm implements M, Countable { function count(): int { return 0; } }
class Pm2 extends Pm {}
class Pm3 extends Pm2 {}
class Pm4 extends Pm2 implements Stringable { function __toString(): string { return ''; } }
class It implements Iterator {
    function current(): mixed { return 0; } function key(): mixed { return 0; }
    function next(): void {} function rewind(): void {} function valid(): bool { return false; }
}
class It2 extends It {}
class It3 extends It2 implements Countable { function count(): int { return 0; } }
class Ag implements IteratorAggregate { function getIterator(): Iterator { return new It; } }
class Ag2 extends Ag {}
abstract class Ab implements I, J, Countable {}
abstract class Ab2 extends Ab {}
class Ab3 extends Ab2 { function count(): int { return 0; } }
enum En { case A; }
enum Eb2: int implements I { case A = 1; }
foreach (['K', 'L', 'M', 'P', 'Q', 'R', 'Q2', 'Q4', 'P3', 'Q3', 'R3', 'E', 'E2', 'E3', 'Ei', 'Ei2', 'Es', 'Ec', 'Ec2',
          'Er', 'Er2', 'Ea', 'Eb', 'Ee', 'G', 'G2', 'S', 'S2', 'Si', 'Si2', 'Ss', 'Ss2', 'Pt', 'Pt2', 'Et', 'Pl', 'Pl2',
          'Pm', 'Pm2', 'Pm3', 'Pm4', 'It', 'It2', 'It3', 'Ag', 'Ag2', 'Ab', 'Ab2', 'Ab3', 'En', 'Eb2',
          'Exception', 'ErrorException', 'Error', 'TypeError', 'ArgumentCountError', 'ValueError', 'ArithmeticError',
          'DivisionByZeroError', 'UnhandledMatchError', 'RuntimeException', 'LogicException', 'InvalidArgumentException',
          'DomainException', 'LengthException', 'OutOfRangeException', 'BadFunctionCallException', 'BadMethodCallException',
          'OutOfBoundsException', 'OverflowException', 'RangeException', 'UnderflowException', 'UnexpectedValueException',
          'JsonException', 'stdClass'] as $c) {
    echo $c, ': ', implode(',', class_implements($c)), "\n";
}
echo implode(',', class_implements(new Ei2)), "\n";
echo implode(',', array_keys(class_implements(new E2))), "\n";
var_dump(class_implements(new Pm2));
