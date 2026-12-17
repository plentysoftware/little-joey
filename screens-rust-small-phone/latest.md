# screens-rust-small-phone: success

- commit: 2057a8b6e854d91284f4264a7c933fc7236c965b
- ref: rust
- run: https://github.com/plentysoftware/little-joey/actions/runs/49990119091
- time: 2026-12-17T06:40:08Z

## Errors
```
```
## End of the log
```
warning: little-joey@0.1.0:      |                                    ^^^^^^^^^^^^^^^
    Finished `release` profile [optimized] target(s) in 1m 24s
     Copying libraries to /home/runner/work/little-joey/little-joey/crates/app/jniLibs
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :shell:preBuild UP-TO-DATE
> Task :shell:preDebugBuild UP-TO-DATE
> Task :shell:processDebugNavigationResources
> Task :app:processDebugNavigationResources
> Task :shell:generateDebugResources
> Task :shell:packageDebugResources
> Task :shell:javaPreCompileDebug
> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :app:javaPreCompileDebug
> Task :shell:mergeDebugAssets
> Task :shell:parseDebugLocalResources
> Task :app:parseDebugLocalResources
> Task :app:mergeDebugAssets
> Task :app:compressDebugAssets
> Task :shell:generateDebugRFile
> Task :app:generateDebugRFile
> Task :app:generateDebugGlobalSynthetics
> Task :shell:compileDebugKotlin NO-SOURCE

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell:bundleLibCompileToJarDebug
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:checkDebugDuplicateClasses
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :app:desugarDebugFileDependencies
> Task :app:mergeDebugJavaResource
> Task :app:mapDebugSourceSetPaths
> Task :shell:writeDebugAarMetadata
> Task :app:compileDebugNavigationResources
> Task :shell:bundleLibRuntimeToDirDebug
> Task :app:checkDebugAarMetadata
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/little-joey/little-joey/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:95:9-96:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:95 to replace other declarations but no other declaration present

> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/little-joey/little-joey/android/app/src/main/AndroidManifest.xml:26:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/little-joey/little-joey/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources
> Task :app:processDebugManifestForPackage
> Task :app:mergeLibDexDebug
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:processDebugResources
> Task :app:mergeExtDexDebug
> Task :app:validateSigningDebug
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :app:mergeDebugNativeLibs
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: liblittle_joey.so. Run with --info option to learn more.

> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for arm64-v8a.
There are no .so files available to package in the APK for armeabi-v7a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797488141777.json

[Incubating] Problems report is available at: file:///home/runner/work/little-joey/little-joey/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 50s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
made-up person seeded and screenshots allowed (files/rust: 2 files)
82 screenshots, 0 problems: out/report.md
```
