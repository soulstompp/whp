<?php
// The request's end: its variables walked from the last back, a freed id taken again; then the
// destructors of the objects left, by id, each new object made from then on taking a new id,
// past every other, so the walk by id reaches it too.
class b { function __destruct() { echo "b::destruct ", spl_object_id($this), "\n"; } }
class a {
    static $b;
    static $new;
    static $max = 4;
    function __destruct() {
        if (self::$max-- <= 0) { echo "a::stop ", spl_object_id($this), "\n"; return; }
        echo "a::destruct ", spl_object_id($this), "\n";
        self::$b = new b;
        $n = new a;
        self::$new[] = $n;
        echo " made ", spl_object_id(self::$b), " ", spl_object_id($n), "\n";
    }
}
class c { function __destruct() { $o = new stdClass; echo "c ", spl_object_id($this), " made ", spl_object_id($o), "\n"; } }
new a;
$x = new stdClass; unset($x);
$g = new c;
$h = new c;
echo "end\n";
