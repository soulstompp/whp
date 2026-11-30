<?php
#[\AllowDynamicProperties]
class A {
    function __set($o, $l) {
        $this->$p = $v;
    }
}
function id($x) {
    echo "id\n";
    return $x;
}
function f() {
    $o = new stdClass;
    $o->$p1 = $v1;
    $o->$p2 = $v2 + 1;
    $o->$p3 = id($v3);
    $o->x = new stdClass;
    $o->x->$p4 = $v4;
    $o->$p5 = $o->$p6 = $v7;
    $a = [];
    $a[$k8] = [$v8];
    $a[$k9 . ""] = $v9;
    $k = 'a';
    $a[$k] = ($k = 'b');
    $o->$k = ($k = 'c');
    var_dump($a, $o);
}
$a = new A();
$op = "" & "";
$a->$op = 0;
f();
echo "Done\n";
