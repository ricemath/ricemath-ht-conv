#!/usr/bin/env bash
# Run from the repository root. Native resources must already be staged by the caller.
set -euo pipefail
mkdir -p target/java-jar/classes target/java-jar/tests target/java-jar/docs
javac --release 22 -Xlint:all -Werror -d target/java-jar/classes java/src/main/java/com/ricemath/htconv/*.java
jar --create --file target/ricemath-ht-conv.jar -C target/java-jar/classes . -C java/src/main/resources native -C . LICENSE-MIT -C . LICENSE-APACHE -C . NOTICE
javac --release 22 -Xlint:all -Werror -cp target/ricemath-ht-conv.jar -d target/java-jar/tests java/src/test/java/com/ricemath/htconv/*.java
separator=:
if [[ "${RUNNER_OS:-}" == Windows || "${OS:-}" == Windows_NT ]]; then separator=';'; fi
env -u RICEMATH_HT_CONV_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= \
  -cp "target/ricemath-ht-conv.jar${separator}target/java-jar/tests" com.ricemath.htconv.BindingTest
java -cp target/java-jar/tests com.ricemath.htconv.PackageTest
javadoc -quiet -Xdoclint:all -Werror -d target/java-jar/docs java/src/main/java/com/ricemath/htconv/*.java
jar --create --file target/ricemath-ht-conv-sources.jar -C java/src/main/java .
jar --create --file target/ricemath-ht-conv-javadoc.jar -C target/java-jar/docs .
