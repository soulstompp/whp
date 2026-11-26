<?php namespace A { class f {} function f() { return "fn"; } } namespace X { use A\f; use function A\f; echo f(), " ", f::class, "\n"; }
