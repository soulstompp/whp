<?php namespace A\print { function f() { return __FUNCTION__; } } namespace A { echo print\f(), "\n"; }
