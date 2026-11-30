<?php class C { public $v = 1; function get() { return static function () { return $this->v; }; } } echo "a\n"; echo (new C)->get()(), "\n";
