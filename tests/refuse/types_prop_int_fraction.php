<?php
class T { public int $n = 0; }
$t = new T;
echo "a\n";
$t->n += 1.5;
var_dump($t->n);
echo "b\n";
