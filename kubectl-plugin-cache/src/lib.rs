use core::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::time;

use indexmap::IndexMap;
use kubectl_plugin_ext::metav1;
use serde_json as json;

#[derive(Clone, Debug, Default)]
pub struct Cache {
    groups: metav1::APIGroupList,
    resources: IndexMap<String, metav1::APIResourceList>,
    took: time::Duration,
    _pad: (),
}

impl Cache {
    pub fn try_load(path: impl AsRef<Path>) -> io::Result<Self> {
        let start = time::Instant::now();
        let cached_resources = CachedResources::new(path);
        let groups = cached_resources.try_load_server_groups()?;
        let resources = cached_resources.try_load_server_resources(&groups)?;
        let took = start.elapsed();
        Ok(Self {
            groups,
            resources,
            took,
            _pad: (),
        })
    }

    pub fn load(path: impl AsRef<Path>) -> Self {
        Self::try_load(path).unwrap_or_default()
    }

    pub fn api_groups(&self) -> Option<metav1::APIGroupList> {
        if self.groups.groups.is_empty() {
            None
        } else {
            Some(self.groups.clone())
        }
    }

    pub fn api_resources(&self) -> Option<Vec<metav1::APIResourceList>> {
        let resources = self.resources.values().cloned().collect::<Vec<_>>();
        if resources.is_empty() {
            None
        } else {
            Some(resources)
        }
    }

    pub fn took(&self) -> time::Duration {
        self.took
    }
}

struct CachedResources {
    path: PathBuf,
}

impl CachedResources {
    const SERVER_GROUPS: &'static str = "servergroups.json";
    const SERVER_RESOURCES: &'static str = "serverresources.json";

    fn new(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref().to_path_buf();
        tracing::trace!(from = %path.display(), "Loading cached resources");
        Self { path }
    }

    fn try_load_server_groups(&self) -> io::Result<metav1::APIGroupList> {
        let path = self.path.join(Self::SERVER_GROUPS);
        load_json(path)
    }

    fn try_load_server_resources(
        &self,
        groups: &metav1::APIGroupList,
    ) -> io::Result<IndexMap<String, metav1::APIResourceList>> {
        groups
            .groups
            .iter()
            .flat_map(|group| group.versions.iter())
            .map(|version| self.try_load_server_group_version_resources(version))
            .map(|result| result.map(|arl| (arl.group_version.clone(), arl)))
            .collect::<io::Result<_>>()
    }

    fn try_load_server_group_version_resources(
        &self,
        version: &metav1::GroupVersionForDiscovery,
    ) -> io::Result<metav1::APIResourceList> {
        let path = self
            .path
            .join(&version.group_version)
            .join(Self::SERVER_RESOURCES);
        load_json(path)
    }
}

#[tracing::instrument(level = "trace", err)]
fn load_json<P, T>(path: P) -> io::Result<T>
where
    P: AsRef<Path> + fmt::Debug,
    T: serde::de::DeserializeOwned,
{
    tracing::trace!("Loading cached data");
    let text = fs::read_to_string(path)?;
    let data = json::from_str(&text)?;
    Ok(data)
}
