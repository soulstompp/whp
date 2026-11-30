<?php class C { public $p = [1, 2]; function m() { return end($this->p); } } $o = new C; echo "a\n"; var_dump($o->m()); var_dump(current($o->p)); var_dump(end((new C)->m())); echo "b\n";
