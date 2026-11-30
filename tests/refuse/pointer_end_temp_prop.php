<?php class C { public $p = [1, 2]; } echo "a\n"; var_dump(end((new C)->p)); echo "b\n"; // refused here
