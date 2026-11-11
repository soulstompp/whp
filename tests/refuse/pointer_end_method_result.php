<?php class C { function m() { return [1, 2]; } static function s() { return [3, 4]; } } $o = new C; echo "a\n"; var_dump(end($o->m())); var_dump(end(C::s())); echo "b\n"; // refused here
