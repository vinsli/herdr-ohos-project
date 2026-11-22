import { DefaultXComponent } from "@ohos-rs/ability";
// TASK-1.4.8: runs the exec/sandbox evidence pass inside this HAP's process.
// Results go to hilog under `herdr-probe spawn:`; the return value is unused.
import { runSpawnTests } from "libherdr_spawnprobe.so";

@Entry
@Component
struct Index {
  aboutToAppear(): void {
    runSpawnTests();
  }

  build() {
    RelativeContainer() {
      DefaultXComponent({ moduleName: "herdr_probe" })
        .width("100%")
        .height("100%");
    }
    .width("100%")
    .height("100%");
  }
}
