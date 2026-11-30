<?php
// Random\Randomizer read back by __unserialize() in every form, the first property it cannot set
// thrown under the exception PHP throws; and a randomizer shown by var_dump, print_r and
// var_export, its engine inside it shown by its own __debugInfo.
$forms = [
  'empty' => [], 'one empty' => [[]], 'engine' => [['engine' => new Random\Engine\Mt19937(2)]],
  'other' => [['other' => 1]], 'two' => [[], []], 'int 0' => [5], 'null 0' => [null], 'str 0' => ['x'],
  'key 1' => [1 => []], 'key s' => ['a' => []], 'engine int' => [['engine' => 5]], 'engine + other' => [['engine' => new Random\Engine\Mt19937(2), 'other' => 1]],
  'other + engine' => [['other' => 1, 'engine' => new Random\Engine\Mt19937(2)]], 'int prop' => [[0 => 1]], 'two others' => [['a' => 1, 'b' => 2]],
  'engine null' => [['engine' => null]], 'engine self' => [['engine' => new Random\Engine\Secure()]], 'empty + other' => [[], ['x' => 1]],
  'nested' => [[[]]], 'engine obj' => [['engine' => new stdClass]],
];
foreach ($forms as $name => $data) {
  $r = new Random\Randomizer(new Random\Engine\Mt19937(1));
  echo "$name: ";
  try { $r->__unserialize($data); echo "took, ", get_class($r->engine), ' ', $r->nextInt(), "\n"; }
  catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(); $p = $e->getPrevious(); while ($p) { echo ' <- ', get_class($p), ': ', $p->getMessage(); $p = $p->getPrevious(); } echo "\n"; }
}
$engines = [new Random\Engine\Mt19937(1), new Random\Engine\PcgOneseq128XslRr64(3), new Random\Engine\Xoshiro256StarStar(5), new Random\Engine\Secure()];
foreach ($engines as $e) { $r = new Random\Randomizer($e); var_dump($r); print_r($r); echo "\n"; }
$r = new Random\Randomizer(new Random\Engine\Mt19937(7)); $r->nextInt();
var_dump([$r, 'x' => $r->engine], $r);
print_r([$r]); echo "\n";
var_dump($r->engine, [$r->engine]);
var_export($r); echo "\n";
$c = hash_init('sha1'); var_dump([$c, $r]);
$r2 = new Random\Randomizer(); var_dump($r2);
