<?php namespace WhpTest; require __DIR__ . '/plugin.php';
// A plugin's names reached from inside their namespace, unqualified.
echo greet('inside'), "\n";
echo ANSWER + 1, "\n";
$c = new Counter(2);
echo $c->add(3), "\n";
var_dump($c instanceof Counter, $c instanceof \WhpTest\Counter, \get_class($c));
echo live(), "\n";
unset($c);
echo live(), "\n";
