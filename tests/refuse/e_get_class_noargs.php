<?php
class J1 { function f() { return get_class(); } } // refused here
echo (new J1)->f(), "\n";
