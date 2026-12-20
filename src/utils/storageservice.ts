import { invoke } from "@tauri-apps/api/core";

const service = "com.tuapp.github-oauth";

export const secureStorage = {
    set: (key: string, value: any) => invoke("storage_set", { service, key, value }),
    get: (key: string) => invoke("storage_get", { service, key }),
    exists: (key: string) => invoke("storage_exists", { service, key }),
    delete: (key: string) => invoke("storage_delete", { service, key }),
    replace: (key: string, value: any) => invoke("storage_replace", { service, key, value }),
    setJson: (key: string, value: any) => invoke("storage_set_json", { service, key, value }),
    getJson: (key: string) => invoke("storage_get_json", { service, key }),
    setMany: (entries: any) => invoke("storage_set_many", { service, entries }),
    deleteMany: (keys: string[]) => invoke("storage_delete_many", { service, keys }),
};