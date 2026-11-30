<?php
class K { function __toString(): string { return "k"; } }
var_dump(array_combine([new K], [1])); // refused here
