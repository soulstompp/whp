<?php
// An object with `__toString` that `implode()` joins, or `in_array()` compares with a string,
// held through a reference: the call takes its string, and the variable keeps the object.
class Named {
    function __construct(public string $n) {}
    function __toString(): string { return $this->n; }
}
$a = new Named('one');
$arr = [0 => &$a, 1 => &$a, 2 => 'two'];
var_dump(implode(',', $arr));
var_dump($arr, $a);
$b = new Named('three');
$list = ['x', &$b];
var_dump(in_array('three', $list), array_search('three', $list), in_array('four', $list));
var_dump($list);
$c = new Named('plain');
$held = [$c, $c];
var_dump(implode('-', $held), $held[0] === $c);
