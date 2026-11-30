<?php namespace A; class C { function n() { return get_class(); } } echo (new C)->n(), "\n"; // refused here
