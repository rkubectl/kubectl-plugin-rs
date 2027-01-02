use kube_client as client;
use kube_client::api;
use kubectl_plugin::Kubectl;

pub use k8s::openapi::api::apps::v1 as appsv1;
pub use k8s::openapi::api::authentication::v1 as authenticationv1;
pub use k8s::openapi::api::authorization::v1 as authorizationv1;
pub use k8s::openapi::api::autoscaling::v2 as autoscalingv2;
pub use k8s::openapi::api::batch::v1 as batchv1;
pub use k8s::openapi::api::core::v1 as corev1;
pub use k8s::openapi::api::rbac::v1 as rbacv1;
pub use k8s::openapi::api::resource::v1 as resourcev1;
pub use k8s::openapi::api::scheduling::v1 as schedulingv1;
pub use k8s::openapi::api::scheduling::v1beta1 as schedulingv1beta1;
pub use k8s::openapi::api::storage::v1 as storagev1;
pub use k8s::openapi::apiextensions_apiserver::pkg::apis::apiextensions::v1 as apiextensionsv1;
pub use k8s::openapi::apimachinery::pkg::apis::meta::v1 as metav1;
pub use k8s::openapi::kube_aggregator::pkg::apis::apiregistration::v1 as apiregistrationv1;

pub mod k8s {
    pub use k8s_openapi as openapi;
}

/// Extends [`Kubectl`] with convenience methods for Kubernetes API resources.
///
/// Cluster-scoped resources can be accessed directly, while namespaced resources
/// accept an optional namespace. If no namespace is provided, the default
/// Kubernetes namespace is used.
pub trait KubectlExt {
    /// Returns an API client for managing `APIServices` in the cluster.
    ///
    /// `APIServices` are cluster-scoped resources that define additional APIs
    /// available on the API server.
    fn apiservices(&self) -> api::Api<apiregistrationv1::APIService> {
        self.cluster_k()
    }

    /// Returns an API client for managing `ClusterRoles` in the cluster.
    ///
    /// `ClusterRoles` are cluster-scoped RBAC resources that define a set of
    /// permissions that can be bound to subjects cluster-wide.
    fn clusterroles(&self) -> api::Api<rbacv1::ClusterRole> {
        self.cluster_k()
    }

    /// Returns an API client for managing `ClusterRoleBindings` in the cluster.
    ///
    /// `ClusterRoleBindings` bind `ClusterRoles` to subjects (users, groups, or
    /// service accounts) across the entire cluster.
    fn clusterrolebindings(&self) -> api::Api<rbacv1::ClusterRoleBinding> {
        self.cluster_k()
    }

    /// Returns an API client for managing `CustomResourceDefinitions` (CRDs).
    ///
    /// CRDs allow you to extend the Kubernetes API with custom resources
    /// specific to your applications.
    fn crds(&self) -> api::Api<apiextensionsv1::CustomResourceDefinition> {
        self.cluster_k()
    }

    /// Returns an API client for managing `DeviceClasses` in the cluster.
    ///
    /// `DeviceClasses` provide vendor-independent categories of devices that can
    /// be allocated to workloads.
    fn devicesclasses(&self) -> api::Api<resourcev1::DeviceClass> {
        self.cluster_k()
    }

    /// Returns an API client for managing `DeviceTaintRules` in the cluster.
    ///
    /// `DeviceTaintRules` prevent devices with matching taints from being
    /// allocated to unsuitable workloads.
    fn devicetaintrules(&self) -> api::Api<resourcev1::DeviceTaintRule> {
        self.cluster_k()
    }

    /// Returns an API client for managing Endpoints in the specified namespace.
    ///
    /// Endpoints track the IP addresses and ports of pods that back a service.
    /// If no namespace is provided, uses the default namespace.
    fn endpoints<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<corev1::Endpoints> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing Nodes in the cluster.
    ///
    /// Nodes represent the worker machines in your cluster, whether virtual
    /// or physical machines.
    fn nodes(&self) -> api::Api<corev1::Node> {
        self.cluster_k()
    }

    /// Returns an API client for managing Namespaces in the cluster.
    ///
    /// Namespaces provide a scope for resource names and allow you to
    /// divide cluster resources between multiple users.
    fn namespaces(&self) -> api::Api<corev1::Namespace> {
        self.cluster_k()
    }

    /// Returns an API client for managing `PersistentVolumes` in the cluster.
    ///
    /// `PersistentVolumes` are cluster-scoped storage resources that exist
    /// independently of any individual pod.
    fn persistentvolumes(&self) -> api::Api<corev1::PersistentVolume> {
        self.cluster_k()
    }

    /// Returns an API client for managing `ResourceSlices` in the cluster.
    ///
    /// `ResourceSlices` publish the devices and resource capacity available from
    /// individual resource drivers.
    fn resourceslices(&self) -> api::Api<resourcev1::ResourceSlice> {
        self.cluster_k()
    }

    /// Returns an API client for managing `StorageClasses` in the cluster.
    ///
    /// `StorageClasses` describe different classes of storage available
    /// and how to provision `PersistentVolumes`.
    fn storageclasses(&self) -> api::Api<storagev1::StorageClass> {
        self.cluster_k()
    }

    /// Returns an API client for managing `ConfigMaps` in the specified namespace.
    ///
    /// `ConfigMaps` store non-confidential configuration data in key-value pairs.
    /// If no namespace is provided, uses the default namespace.
    fn configmaps<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<corev1::ConfigMap> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `DaemonSets` in the specified namespace.
    ///
    /// `DaemonSets` ensure that all (or some) nodes run a copy of a specific pod.
    /// If no namespace is provided, uses the default namespace.
    fn daemonsets<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<appsv1::DaemonSet> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing Deployments in the specified namespace.
    ///
    /// Deployments provide declarative updates for pods and `ReplicaSets`.
    /// If no namespace is provided, uses the default namespace.
    fn deployments<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<appsv1::Deployment> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `HorizontalPodAutoscalers` in the specified namespace.
    ///
    /// `HorizontalPodAutoscalers` automatically scale the number of pods in a deployment,
    /// replica set, or stateful set based on observed metrics.
    /// If no namespace is provided, uses the default namespace.
    fn horizontalpodautoscalers<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<autoscalingv2::HorizontalPodAutoscaler> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing Jobs in the specified namespace.
    ///
    /// Jobs run pods to completion and ensure that a specified number of
    /// pods successfully terminate. If no namespace is provided, uses the default namespace.
    fn jobs<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<batchv1::Job> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `CronJobs` in the specified namespace.
    ///
    /// `CronJobs` create Jobs on a repeating schedule based on a cron expression.
    /// If no namespace is provided, uses the default namespace.
    fn cronjobs<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<batchv1::CronJob> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `PersistentVolumeClaims` in the specified namespace.
    ///
    /// `PersistentVolumeClaims` are requests for storage by users that can be
    /// bound to `PersistentVolumes`. If no namespace is provided, uses the default namespace.
    fn persistentvolumeclaims<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<corev1::PersistentVolumeClaim> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `PodGroups` in the specified namespace.
    ///
    /// `PodGroups` represent scheduling groups of interdependent pods.
    /// If no namespace is provided, uses the default namespace.
    fn podgroups<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<schedulingv1beta1::PodGroup> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `ReplicaSets` in the specified namespace.
    ///
    /// `ReplicaSets` ensure that a specified number of pod replicas are running
    /// at any given time. If no namespace is provided, uses the default namespace.
    fn replicasets<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<appsv1::ReplicaSet> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `ResourceClaims` in the specified namespace.
    ///
    /// `ResourceClaims` describe a request for specific resources that can be
    /// allocated to a workload. If no namespace is provided, uses the default namespace.
    fn resourceclaims<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<resourcev1::ResourceClaim> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `ResourceClaimTemplates` in the specified namespace.
    ///
    /// `ResourceClaimTemplates` define reusable specifications for resource claims.
    /// If no namespace is provided, uses the default namespace.
    fn resourceclaimtemplates<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<resourcev1::ResourceClaimTemplate> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing Roles in the specified namespace.
    ///
    /// Roles define a set of permissions within a particular namespace.
    /// If no namespace is provided, uses the default namespace.
    fn roles<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<rbacv1::Role> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `RoleBindings` in the specified namespace.
    ///
    /// `RoleBindings` bind Roles or `ClusterRoles` to subjects within a specific namespace.
    /// If no namespace is provided, uses the default namespace.
    fn rolebindings<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<rbacv1::RoleBinding> {
        self.namespaced_k(namespace)
    }
    /// Returns an API client for managing Secrets in the specified namespace.
    ///
    /// Secrets store sensitive data such as passwords, OAuth tokens, and SSH keys.
    /// If no namespace is provided, uses the default namespace.
    fn secrets<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<corev1::Secret> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing Pods in the specified namespace.
    ///
    /// Pods are the smallest deployable units of computing that can be created
    /// and managed in Kubernetes. If no namespace is provided, uses the default namespace.
    fn pods<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<corev1::Pod> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `ServiceAccounts` in the specified namespace.
    ///
    /// `ServiceAccounts` provide an identity for processes that run in pods
    /// and are used for authentication to the Kubernetes API.
    /// If no namespace is provided, uses the default namespace.
    fn serviceaccounts<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<corev1::ServiceAccount> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing Services in the specified namespace.
    ///
    /// Services define a logical set of pods and a policy by which to access them,
    /// providing stable networking for dynamic pod sets.
    /// If no namespace is provided, uses the default namespace.
    fn services<'a>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<corev1::Service> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing `StatefulSets` in the specified namespace.
    ///
    /// `StatefulSets` manage the deployment and scaling of pods with persistent
    /// identities and stable network identities.
    /// If no namespace is provided, uses the default namespace.
    fn statefulsets<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<appsv1::StatefulSet> {
        self.namespaced_k(namespace)
    }

    /// Returns an API client for managing Workloads in the specified namespace.
    ///
    /// Workloads describe scheduling requirements and resource usage for a group
    /// of pods. If no namespace is provided, uses the default namespace.
    fn workloads<'a>(
        &self,
        namespace: impl Into<Option<&'a str>>,
    ) -> api::Api<schedulingv1beta1::Workload> {
        self.namespaced_k(namespace)
    }

    /// Creates a cluster-scoped API client for the specified Kubernetes resource type.
    ///
    /// This method is used internally by other methods to create API clients for
    /// cluster-scoped resources that are not bound to a specific namespace.
    fn cluster_k<K>(&self) -> api::Api<K>
    where
        K: client::Resource<Scope = k8s::openapi::ClusterResourceScope>,
        <K as client::Resource>::DynamicType: Default,
    {
        self.api()
    }

    /// Creates a namespace-scoped API client, using either the provided namespace or the default.
    ///
    /// This is a utility method that conditionally creates either a specific namespaced
    /// API client or uses the default namespace depending on the input parameter.
    fn namespaced_k<'a, K>(&self, namespace: impl Into<Option<&'a str>>) -> api::Api<K>
    where
        K: client::Resource<Scope = k8s::openapi::NamespaceResourceScope>,
        <K as client::Resource>::DynamicType: Default,
    {
        let namespace = namespace.into();
        if let Some(namespace) = namespace {
            self.namespaced_api(namespace)
        } else {
            self.default_namespaced_api()
        }
    }

    /// Creates an API client for the specified Kubernetes resource type.
    ///
    /// Cluster-scoped resources are returned for all namespaces, while the
    /// namespace-specific methods use the corresponding namespaced API client.
    fn api<K>(&self) -> api::Api<K>
    where
        K: client::Resource,
        <K as client::Resource>::DynamicType: Default;

    /// Creates a namespace-scoped API client using the default namespace.
    ///
    /// This method is used internally to create API clients for namespaced resources
    /// when no specific namespace is provided.
    fn default_namespaced_api<K>(&self) -> api::Api<K>
    where
        K: client::Resource<Scope = k8s::openapi::NamespaceResourceScope>,
        <K as client::Resource>::DynamicType: Default;

    /// Creates a namespace-scoped API client for the specified namespace.
    ///
    /// This method is used internally to create API clients for namespaced resources
    /// within a specific namespace.
    fn namespaced_api<K>(&self, namespace: &str) -> api::Api<K>
    where
        K: client::Resource<Scope = k8s::openapi::NamespaceResourceScope>,
        <K as client::Resource>::DynamicType: Default;
}

impl KubectlExt for Kubectl {
    fn api<K>(&self) -> api::Api<K>
    where
        K: kube_client::Resource,
        <K as kube_client::Resource>::DynamicType: Default,
    {
        api::Api::<K>::all(self.client().clone())
    }

    fn default_namespaced_api<K>(&self) -> api::Api<K>
    where
        K: kube_client::Resource<Scope = k8s::openapi::NamespaceResourceScope>,
        <K as kube_client::Resource>::DynamicType: Default,
    {
        api::Api::<K>::default_namespaced(self.client().clone())
    }

    fn namespaced_api<K>(&self, namespace: &str) -> api::Api<K>
    where
        K: kube_client::Resource<Scope = k8s::openapi::NamespaceResourceScope>,
        <K as kube_client::Resource>::DynamicType: Default,
    {
        api::Api::<K>::namespaced(self.client().clone(), namespace)
    }
}
