<?php namespace A { function f() { return "a"; } } namespace B { use function A\f; echo f(), "\n"; }
