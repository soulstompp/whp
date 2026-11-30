<?php
#[AllowDynamicProperties]
class C {
    function error($_, $msg) {
        echo $msg, "\n";
        $this->a = 12345;
    }
}
$c = new C;
set_error_handler([$c, 'error']);
$c->a %= 10; // refused here
var_dump($c->a);
