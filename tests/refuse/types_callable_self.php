<?php
class C {
    public static function m() {}
    public function check(callable $c) { return "ok"; } // refused here
    public function run() { echo $this->check('self::m'), "\n"; }
}
echo "a\n";
(new C)->run();
