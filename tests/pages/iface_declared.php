<?php
echo "1: ", class_exists('TS') ? "y" : "n", class_exists('TU') ? "y" : "n", "\n";
class TS { function __toString(): string { return "ts"; } }
class TU { function __toString() { return "tu"; } }
echo "2: ", implode(",", class_implements('TS')), "|", implode(",", class_implements('TU')), "\n";
class ITR implements Iterator { function current(): mixed { return 1; } function key(): mixed { return 1; } function next(): void {} function rewind(): void {} function valid(): bool { return false; } }
echo "3: ", implode(",", class_implements('ITR')), "\n";
class AG implements IteratorAggregate { function getIterator(): Iterator { return new ITR; } }
echo "4: ", implode(",", class_implements('AG')), "\n";
class MIX implements Countable, ArrayAccess, IteratorAggregate { function count(): int { return 0; } function offsetExists($o): bool { return false; } function offsetGet($o): mixed { return 1; } function offsetSet($o, $v): void {} function offsetUnset($o): void {} function getIterator(): Traversable { return new ITR; } function __toString(): string { return ""; } }
echo "5: ", implode(",", class_implements('MIX')), "\n";
class SUB extends ITR implements Countable { function count(): int { return 0; } }
echo "6: ", implode(",", class_implements('SUB')), "\n";
interface MyIt extends Iterator {}
class MI implements MyIt { function current(): mixed { return 1; } function key(): mixed { return 1; } function next(): void {} function rewind(): void {} function valid(): bool { return false; } }
echo "7: ", implode(",", class_implements('MI')), "|", implode(",", class_implements('MyIt')), "\n";
echo "8: ", interface_exists('Countable') ? "y" : "n", interface_exists('traversable') ? "y" : "n", class_exists('Iterator') ? "y" : "n", interface_exists('Stringable') ? "y":"n", "\n";
$t = new TS; $u = new TU;
echo "9: ", $t instanceof Stringable ? "y" : "n", $u instanceof Stringable ? "y" : "n", (new ITR) instanceof Traversable ? "y" : "n", (new AG) instanceof Traversable ? "y":"n", (new MI) instanceof Iterator ? "y" : "n", "\n";
echo "10: ", is_countable(new MIX) ? "y" : "n", is_countable([]) ? "y" : "n", is_countable($t) ? "y" : "n", is_iterable(new AG) ? "y" : "n", is_iterable([1]) ? "y" : "n", is_iterable($t) ? "y" : "n", is_iterable(1) ? "y" : "n", is_countable(1) ? "y":"n", "\n";
class STS extends TS {}
echo "11: ", implode(",", class_implements('STS')), "\n";
class TSC implements Countable { function count(): int { return 1; } function __toString(): string { return ""; } }
echo "12: ", implode(",", class_implements('TSC')), "\n";
class TSS implements Stringable { function __toString(): string { return ""; } }
echo "13: ", implode(",", class_implements('TSS')), "\n";
echo "14: ", implode(",", get_class_methods('MIX')), "\n";
abstract class ABI implements Iterator {}
echo "15: ", implode(",", get_class_methods('ABI')), "\n";
echo "16: ", method_exists('ABI', 'current') ? "y" : "n", "\n";
