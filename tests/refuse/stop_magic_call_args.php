<?php
namespace N;
echo "before\n";
class C {
    static function __callStatic(string $n, \Countable $args) {}
}
