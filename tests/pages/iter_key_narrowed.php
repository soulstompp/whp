<?php
// A method of Iterator's whose return type narrows PHP's mixed is no deprecation.
class Keys implements Iterator {
    private $i = 0;
    function current(): int { return $this->i * 10; }
    function key(): int { return $this->i; }
    function next(): void { $this->i++; }
    function rewind(): void { $this->i = 0; }
    function valid(): bool { return $this->i < 3; }
}
foreach (new Keys as $k => $v) { echo "$k => $v\n"; }
class Named implements Iterator {
    private $i = 0;
    function current(): string { return "v{$this->i}"; }
    function key(): string { return "k{$this->i}"; }
    function next(): void { $this->i++; }
    function rewind(): void { $this->i = 0; }
    function valid(): bool { return $this->i < 2; }
}
foreach (new Named as $k => $v) { echo "$k => $v\n"; }
