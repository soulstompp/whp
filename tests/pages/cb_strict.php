<?php declare(strict_types=1);
var_dump(array_map(fn(int $x) => $x, ["5"]));
try { var_dump(array_map(fn(int $x) => $x, ["a"])); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
