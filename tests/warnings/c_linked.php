<?php
// PHP deprecates a method whose return type does not fit the one PHP's interface declares as it
// links the class, when the class's statement runs: once, where the class takes the interface.
echo "before\n";
if (true) { class F implements Countable { function count() { return 0; } } }
class G implements JsonSerializable, Countable { function jsonSerialize() { return 1; } function count() { return 1; } }
class H extends G {}
class B implements Countable { function count(): string { return ""; } }
class W implements Countable { #[\ReturnTypeWillChange] function count() { return 2; } }
echo count(new F), count(new H), json_encode(new G), count(new W), "\n";
echo "after\n";
