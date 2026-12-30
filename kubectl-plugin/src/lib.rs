use std::env;
use std::fmt;

use kube_client as kclient;
use serde_saphyr as yaml;
use tracing::debug;
use tracing::error;
use tracing::info;

pub use namespace::Namespace;
pub use options::KubeConfigOptions;
pub use options::KubeapiOptions;

#[cfg(feature = "camino")]
type KubePathBuf = camino::Utf8PathBuf;

#[cfg(not(feature = "camino"))]
type KubePathBuf = std::path::PathBuf;

mod kubeconfig;
mod namespace;
mod options;

/// Kubeapi is a higher-level Kubernetes API client that provides additional features
/// such as caching, namespace management, and easier access to common Kubernetes resources.
#[derive(Clone, Debug)]
pub struct Kubeapi {
    config: kclient::Config,
    kubeconfig: kclient::config::Kubeconfig,
    namespace: Namespace,
    options: KubeapiOptions,
    debug: bool,
}

impl Kubeapi {
    pub async fn new(
        config: &KubeConfigOptions,
        options: &KubeapiOptions,
        debug: bool,
    ) -> kclient::Result<Self> {
        let config_options = config.kube_config_options();
        let options = options.clone();
        let namespace = default();
        // let cache = cache::Cache::default();
        let (config, kubeconfig) = Self::kubeconfig(config_options, debug)
            .await
            .inspect_err(|err| error!(%err, "from_kubeconfig"))?;

        Ok(Self {
            config,
            kubeconfig,
            namespace,
            options,
            debug,
        })
    }

    /// Create a `Kubeapi` instance configured to connect to a local Kubernetes cluster.
    /// This is useful for development and testing purposes.
    /// It assumes the cluster is accessible at `http://localhost:6443`.
    /// Note: This instance does not load any kubeconfig file and uses default settings.
    pub fn local() -> Self {
        let cluster_url = http::Uri::from_static("http://localhost:6443");
        let config = kclient::Config::new(cluster_url);
        Self {
            config,
            kubeconfig: default(),
            // cache: default(),
            namespace: default(),
            debug: default(),
            options: default(),
        }
    }

    pub fn cluster_url(&self) -> String {
        self.config.cluster_url.to_string()
    }

    pub fn debug(&self, item: impl fmt::Debug) {
        if self.debug {
            info!("{item:?}")
        }
    }

    /// Create a kube::Client from the current configuration.
    pub fn client(&self) -> kclient::Result<kclient::Client> {
        let config = self.config.clone();
        kclient::Client::try_from(config)
    }

    /// Set the namespace for the Kubeapi instance.
    /// This method returns a new instance with the updated namespace.
    pub fn with_namespace(self, namespace: Namespace) -> Self {
        Self { namespace, ..self }
    }

    /// Get the current namespace of the Kubeapi instance.
    pub fn namespace(&self) -> &Namespace {
        &self.namespace
    }

    pub fn show_namespace(&self) -> bool {
        matches!(self.namespace, Namespace::All)
    }

    pub fn inspect<K>(&self, k: &K)
    where
        K: serde::Serialize,
    {
        if self.debug {
            let k = yaml::to_string(k).unwrap_or_default();
            info!("{k}");
        }
    }

    pub fn inspect_err(&self, err: &kclient::Error) {
        if self.debug {
            info!("{err:?}");
        }
    }
}

fn default<T: Default>() -> T {
    T::default()
}
