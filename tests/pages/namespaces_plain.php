<?php namespace Foo; function f() { return __NAMESPACE__; } echo f(), " ", \Foo\f(), "\n";
