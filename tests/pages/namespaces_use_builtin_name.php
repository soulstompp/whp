<?php namespace A { function count($x) { return "mine"; } } namespace { use function A\count; echo count([]), \count([]), "\n"; }
