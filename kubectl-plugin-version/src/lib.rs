use std::fmt;

use k8s_openapi::apimachinery::pkg::version::Info;

k8s_openapi::k8s_if_1_33! {
    pub const K8S_CLIENT_VERSION: &str = "1.33";
}
k8s_openapi::k8s_if_1_34! {
    pub const K8S_CLIENT_VERSION: &str = "1.34";
}
k8s_openapi::k8s_if_1_35! {
    pub const K8S_CLIENT_VERSION: &str = "1.35";
}
k8s_openapi::k8s_if_1_36! {
    pub const K8S_CLIENT_VERSION: &str = "1.36";
}
k8s_openapi::k8s_if_1_37! {
    pub const K8S_CLIENT_VERSION: &str = "1.37";
}

#[derive(Clone, Debug)]
pub struct KubeapiVersion {
    info: Info,
}

impl KubeapiVersion {
    pub fn info(&self) -> &Info {
        &self.info
    }

    pub fn client_version(&self) -> &str {
        K8S_CLIENT_VERSION
    }
}

impl fmt::Display for KubeapiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Info {
            build_date,
            compiler,
            emulation_major,
            emulation_minor,
            git_commit,
            git_tree_state,
            git_version,
            go_version,
            major,
            min_compatibility_major,
            min_compatibility_minor,
            minor,
            platform,
        } = &self.info;

        f.write_fmt(format_args!("Client k8s version: {K8S_CLIENT_VERSION}"))?;
        f.write_fmt(format_args!("Server k8s version: {major}.{minor}"))?;
        f.write_fmt(format_args!("Server git version: {git_version}"))?;
        f.write_fmt(format_args!("Server git commit:  {git_commit}"))?;
        f.write_fmt(format_args!("Server git state:   {git_tree_state}"))?;
        f.write_fmt(format_args!("Server platform:    {platform}"))?;
        f.write_fmt(format_args!("Server go version:  {go_version}"))?;
        f.write_fmt(format_args!("Server build date:  {build_date}"))?;
        f.write_fmt(format_args!("Server compiler:    {compiler}"))?;
        f.write_fmt(format_args!("Server compiler:    {compiler}"))?;
        if let Some((major, minor)) = min_compatibility_major
            .as_ref()
            .zip(min_compatibility_minor.as_ref())
        {
            f.write_fmt(format_args!("Server min compat:  {major}.{minor}"))?;
        }
        if let Some((major, minor)) = emulation_major.as_ref().zip(emulation_minor.as_ref()) {
            f.write_fmt(format_args!("Server emulation:   {major}.{minor}"))?;
        }
        Ok(())
    }
}

pub trait KubectlPluginVersion {
    fn version(&self) -> impl Future<Output = kube_client::Result<KubeapiVersion>> + Send;
}

impl KubectlPluginVersion for kube_client::Client {
    async fn version(&self) -> kube_client::Result<KubeapiVersion> {
        self.apiserver_version()
            .await
            .map(|info| KubeapiVersion { info })
    }
}
