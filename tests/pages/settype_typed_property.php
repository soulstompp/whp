<?php
// `settype()` of a typed property, or of a reference one holds: the value converted, then taken
// as the property's type takes an assignment, or the TypeError PHP throws, the property as it was.
class Test {
    public int $x = 42;
    public ?int $n = 1;
    public float $f = 1.5;
    public string $s = 'a';
    public int|string $u = 5;
}
$t = new Test;
var_dump(settype($t->x, 'string'), $t->x);
settype($t->n, 'null');
settype($t->f, 'int');
settype($t->s, 'int');
settype($t->u, 'string');
var_dump($t->n, $t->f, $t->s, $t->u);
settype($t->x, 'float');
var_dump($t->x);
settype($t->x, 'bool');
var_dump($t->x);
foreach ([['x', 'array'], ['x', 'null'], ['s', 'object']] as [$p, $type]) {
    try {
        settype($t->$p, $type);
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
}
var_dump($t);
$r = &$t->x;
settype($r, 'string');
var_dump($r, $t->x);
