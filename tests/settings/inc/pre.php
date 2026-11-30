<?php
echo "[prepended] ", __FILE__ === __DIR__ . "/pre.php" ? "its own file" : __FILE__, " ", var_export(function_exists("main_fn"), true), "\n";
$shared = "from the prepend";
function pre_fn($s) { throw new RuntimeException("thrown in the prepend's function"); }
class Held { function __construct(public string $n) {} function __destruct() { echo "gone: {$this->n}\n"; } }
$held_pre = new Held("prepended");
