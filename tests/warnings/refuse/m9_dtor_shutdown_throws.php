<?php
class C {
    public function __destruct() {
        static $again = true;
        echo "gone ", spl_object_id($this), "\n";
        if ($again) {
            $again = false;
            $c = new C;
        }
        throw new Exception("from " . spl_object_id($this)); // refused here
    }
}
$c = new C;
echo "end\n";
