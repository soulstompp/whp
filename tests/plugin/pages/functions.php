<?php
// A plugin's functions called as built-ins: their values, what they write, their constants.
echo WhpTest\greet('world'), "\n";
echo WhpTest\greet('PHP', 3), "\n";
echo \WhpTest\GREET('case'), "\n";
$n = WhpTest\shout("quiet words\n");
echo $n, "\n";
var_dump(WhpTest\kinds(5, 2, 0));
var_dump(WhpTest\kinds('7', '1.5', 'yes', 12));
var_dump(WhpTest\kinds(1, 1.25, true, null));
var_dump(WhpTest\tally(['a', 'b', 'a', 'c', 'a', 3, 3]));
var_dump(WhpTest\tally([]));
var_dump(WhpTest\ANSWER, WhpTest\VERSION);
var_dump(defined('WhpTest\ANSWER'), function_exists('WhpTest\greet'), function_exists('whptest\GREET'));
echo WhpTest\greet(...['spread', 2]), "\n";
$words = ['x' => 'one', 'y' => 'two', 'z' => 'one'];
$t = WhpTest\tally($words);
$t['one'] += 10;
var_dump($t, $words);
echo strlen(WhpTest\greet(str_repeat('ab', 3))), "\n";
